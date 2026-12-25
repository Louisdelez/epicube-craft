//! Les deux boss de la Suisse.
//!
//! Le Rollibock (lot B13), belier de glace du grand glacier. Son nom, crie dans un cor des Alpes, le reveille. Il charge,
//! brise la glace sous les pieds, et lache des crues. Sa cuirasse de glace arrete presque tout : c'est en tombant dans
//! une crevasse, ou dans un trou qu'il a fait lui-meme, qu'il se brise.
//!
//! Le dragon du Pilate (lot B14) dort dans son antre, sur les hauteurs. Reveille, il tourne autour du sommet, souffle des
//! bourrasques et plonge. Le vent tourne : une fleche ne porte que si on l'a dans le dos. Son plongeon manque le laisse
//! a terre, et c'est la qu'une lame lui fait mal.
//!
//! Comme ceux des USA, leur cuirasse s'epaissit d'une moitie par joueur de plus, et chacun de ceux qui se sont battus
//! recoit sa legende, une seule fois.
use super::boss_usa::{cuirasse, A_BOUT, CHERCHE, FONCE, FRAPPE, VAPEUR};
use super::*;
use shared::apport as ap;
use shared::proto::sound as son;
use shared::suisse::betes::*;
use shared::suisse::contrees::*;
use shared::usa::dits::dit;
use shared::usa::faune::geste;

type Joueur = (u32, Vec3, Option<shared::items::Id>, bool);

/// Le dragon dort.
pub(super) const DORT: u8 = 6;

/// Ce que leur cuirasse laisse passer.
const GLACE: f64 = 0.15;
const ECAILLES: f64 = 0.6;
/// Une chute dans une crevasse lui coute cette part de sa vie.
const CHUTE: f64 = 0.12;
/// Le vent du sommet tourne toutes les vingt secondes, et porte jusque-la.
const VENT: u64 = 400;
pub(crate) const SOMMET: f64 = 48.0;
/// Huit jours avant que l'un ou l'autre ne revienne.
const REPOS: u64 = 8;

fn plat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}

/// D'ou souffle le vent du sommet a ce moment : une direction, a plat.
pub(crate) fn vent_du_sommet(tick: u64, chez: Vec3) -> Vec3 {
    let h = shared::util::hash((tick / VENT) as i32, chez.x as i32, chez.z as i32, 0xD4A6);
    let a = (h % 8) as f64 * std::f64::consts::FRAC_PI_4;
    Vec3::new(a.sin(), 0.0, a.cos())
}

/// Sur le glacier : la ou il vit.
fn sur_le_glacier(p: shared::gen::Pays) -> bool {
    matches!(p, GRAND_GLACIER | CIMES)
}

impl crate::tour::Tour<'_> {
    /// Le Rollibock.
    pub(super) fn rollibock(&mut self, m: &mut Mob, players: &[Joueur], speed: f64, difficulty: u8, paths: &mut u32, acts: &mut Vec<Act>) -> Option<(Vec3, Option<Vec3>)> {
        let chez = *m.am.faune.chez.get_or_insert(m.pos);
        let combattants = players.iter().filter(|p| !p.3 && p.1.distance(m.pos) < 48.0).count();
        cuirasse(m, if m.am.faune.phase == A_BOUT { 1.0 } else { GLACE }, combattants);
        m.am.faune.temps -= 1;
        let bouffee = |acts: &mut Vec<Act>, kind: u8, p: Vec3, large: f32, n: u16| acts.push(Act::Send(ServerMsg::Particles { kind, pos: p.to_array(), delta: [large, large * 0.3, large], speed: 0.05, count: n }));
        let Some((id, p, d)) = self.voyageur(m, players, 56.0).filter(|p| p.1.distance(chez) < 72.0) else {
            (m.target, m.am.faune.phase) = (None, CHERCHE);
            m.am.faune.garde += 1;
            // Trente secondes sans personne : la glace le reprend.
            if m.am.faune.garde > 600 && !m.pet.kept {
                bouffee(acts, 74, m.pos + Vec3::Y, 1.2, 60);
                m.dead = true;
            }
            return Some((Vec3::ZERO, None));
        };
        m.am.faune.garde = 0;
        m.target = Some(id);
        let dir = plat(p - m.pos).normalize_or_zero();
        let fini = m.am.faune.temps <= 0;
        // Tombe : le sol sur lequel il chargeait est a plus de deux blocs au-dessus de lui.
        if m.am.faune.phase != A_BOUT && m.on_ground {
            let o = cell(m.pos);
            let bord = (2..=5).any(|h| [(2, 0), (-2, 0), (0, 2), (0, -2)].iter().filter(|(a, b)| self.srv.world.get([o[0] + a, o[1] + h, o[2] + b]).is_some_and(|(b, k)| blocks::solid(b, k))).count() >= 3);
            if bord {
                m.hp -= m.max_hp() * CHUTE;
                m.am.faune.vie = m.hp;
                self.sound(o, son::BETE, son::BETE_FEND);
                bouffee(acts, 74, m.pos + Vec3::Y, 1.5, 80);
                (m.am.faune.phase, m.am.faune.temps, m.am.faune.but) = (A_BOUT, 160, None);
                for q in players.iter().filter(|q| q.1.distance(m.pos) < 40.0).map(|q| q.0).collect::<Vec<_>>() {
                    self.info(q, &dit("Il est dans la crevasse, et sa cuirasse est fendue. Frappez !", &[]));
                }
                return Some((Vec3::ZERO, None));
            }
        }
        match m.am.faune.phase {
            // Il se cabre, puis casse la glace tout autour.
            FRAPPE => {
                (m.am.faune.geste, m.am.faune.reste) = (geste::LEVE, 2);
                if fini {
                    self.sound(cell(m.pos), son::BETE, son::BETE_MARTEAU);
                    bouffee(acts, 74, m.pos + Vec3::Y * 0.3, 3.0, 80);
                    for q in players.iter().filter(|q| !q.3 && plat(q.1 - m.pos).length() < 6.0 && (q.1.y - m.pos.y).abs() < 1.8) {
                        if self.srv.clients.get(&q.0).is_some_and(|c| c.on_ground) {
                            acts.push(Act::Hurt(q.0, m.melee(), plat(q.1 - m.pos).normalize_or_zero() * 7.0 + Vec3::Y * 9.0, m.id));
                        }
                    }
                    let la = m.pos + dir * 5.0;
                    self.plus(move |s| s.crever_la_glace(la));
                    (m.am.faune.phase, m.am.faune.temps, m.am.faune.geste, m.am.faune.reste) = (CHERCHE, 40, geste::ABAT, 12);
                }
                Some((Vec3::ZERO, Some(dir)))
            }
            // La crue : une vague d'eau de fonte, droit devant ; de cote, ou plus haut, elle passe.
            VAPEUR => {
                (m.am.faune.geste, m.am.faune.reste) = (geste::SOUFFLE, 2);
                let devant = Vec3::new(m.yaw.sin(), 0.0, m.yaw.cos());
                let t = 60 - m.am.faune.temps;
                if t > 20 {
                    let front = (t - 20) as f64 * 0.45;
                    if t % 3 == 0 {
                        let cote = Vec3::new(devant.z, 0.0, -devant.x);
                        for k in [-3.0, 0.0, 3.0] {
                            bouffee(acts, 19, m.pos + devant * (front + 1.0) + cote * k + Vec3::Y * 0.4, 1.0, 24);
                        }
                    }
                    for q in players.iter().filter(|q| !q.3 && (q.1.y - m.pos.y).abs() < 1.6) {
                        let e = plat(q.1 - m.pos);
                        let (loin, travers) = (e.dot(devant), (e - devant * e.dot(devant)).length());
                        if (loin - front).abs() < 1.4 && travers < 4.5 && t % 5 == 0 {
                            acts.push(Act::Hurt(q.0, 3.0, devant * 13.0 + Vec3::Y * 5.0, m.id));
                            let v = q.0;
                            self.plus(move |s| {
                                if let Some(c) = s.clients.get_mut(&v) {
                                    c.frozen = (c.frozen + 40).min(200);
                                    c.stats_dirty = true;
                                }
                            });
                        }
                    }
                }
                if fini {
                    (m.am.faune.phase, m.am.faune.temps) = (CHERCHE, 40);
                }
                Some((Vec3::ZERO, Some(if t < 20 { dir } else { devant })))
            }
            // La charge : il gratte une seconde, puis file tout droit, trou ou pas.
            FONCE => {
                let Some((cap, t)) = m.am.faune.but else {
                    (m.am.faune.phase, m.am.faune.temps) = (CHERCHE, 30);
                    return Some((Vec3::ZERO, None));
                };
                if t > 60 {
                    (m.am.faune.geste, m.am.faune.reste) = (geste::DRESSE, 2);
                    m.am.faune.but = Some((dir, t - 1));
                    return Some((Vec3::ZERO, Some(dir)));
                }
                m.am.faune.but = (t > 0).then_some((cap, t - 1));
                let (la, hw) = (m.pos, m.dims().0);
                for q in players.iter().filter(|q| !q.3 && plat(q.1 - la).length() < hw + 1.1 && (q.1.y - la.y).abs() < 2.5) {
                    if m.am.faune.coup <= 0 {
                        acts.push(Act::Hurt(q.0, m.melee() + 1.0, cap * 16.0 + Vec3::Y * 7.0, m.id));
                        m.am.faune.coup = 20;
                    }
                }
                if t < 52 && plat(m.vel).length() < 1.5 && m.on_ground {
                    self.sound(cell(m.pos), son::BETE, son::BETE_MARTEAU);
                    (m.am.faune.phase, m.am.faune.temps, m.am.faune.but) = (A_BOUT, 60, None);
                }
                Some((cap * speed * 2.7, Some(cap)))
            }
            A_BOUT => {
                (m.am.faune.geste, m.am.faune.reste) = (geste::EPUISE, 2);
                if fini {
                    // D'un bond, il ressort de la crevasse.
                    (m.am.faune.phase, m.am.faune.temps) = (CHERCHE, 25);
                    if let Some(y) = self.srv.top_solid(chez.x as i32, chez.z as i32).filter(|y| *y as f64 > m.pos.y + 1.5) {
                        let o = cell(m.pos);
                        let bord = (2..8).flat_map(|r| [(r, 0), (-r, 0), (0, r), (0, -r)]).find_map(|(a, b)| {
                            let h = self.srv.top_solid(o[0] + a, o[2] + b)?;
                            let q = Vec3::new((o[0] + a) as f64 + 0.5, h as f64 + 1.0, (o[2] + b) as f64 + 0.5);
                            (q.y > m.pos.y + 1.0 && self.srv.fits(ROLLIBOCK, q)).then_some(q)
                        });
                        m.pos = bord.unwrap_or(Vec3::new(chez.x, y as f64 + 1.0, chez.z));
                        m.vel = Vec3::Y * 5.0;
                    }
                }
                Some((Vec3::ZERO, None))
            }
            _ => {
                if fini {
                    if d < 5.0 {
                        (m.am.faune.phase, m.am.faune.temps) = (FRAPPE, 24);
                    } else if d < 14.0 && self.rng.chance(0.4) {
                        (m.am.faune.phase, m.am.faune.temps) = (VAPEUR, 60);
                        self.sound(cell(m.pos), son::BETE, son::BETE_SOUFFLE);
                    } else if d < 30.0 {
                        (m.am.faune.phase, m.am.faune.temps, m.am.faune.but) = (FONCE, 0, Some((dir, 80)));
                        self.sound(cell(m.pos), son::BETE, son::BETE_GRONDE);
                    }
                }
                Some((if d > 3.0 { steer(&self.srv.world, m, p, speed, difficulty, &mut self.rng, paths) } else { Vec3::ZERO }, Some(dir)))
            }
        }
    }

    /// Le dragon du Pilate : ce qu'il veut, combien il tourne vite, ou il regarde.
    pub(super) fn dragon(&mut self, m: &mut Mob, players: &[Joueur], sol: f64, acts: &mut Vec<Act>) -> (Vec3, f64, Option<Vec3>) {
        let chez = *m.am.faune.chez.get_or_insert(m.pos);
        let combattants = players.iter().filter(|p| !p.3 && p.1.distance(chez) < SOMMET * 1.4).count();
        let part = match m.am.faune.phase {
            A_BOUT | DORT => 1.0,
            _ => ECAILLES,
        };
        let touche = cuirasse(m, part, combattants);
        m.am.faune.temps -= 1;
        let fini = m.am.faune.temps <= 0;
        let proie = self.voyageur(m, players, 80.0).filter(|p| p.1.distance(chez) < SOMMET * 1.4);
        if m.am.faune.phase == DORT {
            (m.am.faune.geste, m.am.faune.reste) = (geste::COUCHE, 3);
            // Qui marche a pas de loup ne le reveille pas.
            let bruit = proie.is_some_and(|(id, _, d)| d < 9.0 && !self.accroupi(id) || d < 3.0);
            if !touche && !bruit {
                return (Vec3::new(0.0, (sol - m.pos.y).clamp(-3.0, 0.0), 0.0), 0.5, None);
            }
            (m.am.faune.phase, m.am.faune.temps) = (CHERCHE, 100);
            self.sound(cell(m.pos), son::BETE, son::BETE_GEANTE);
            for q in players.iter().filter(|q| q.1.distance(chez) < SOMMET).map(|q| q.0).collect::<Vec<_>>() {
                self.info(q, &dit("Le dragon ouvre un œil. Le vent tourne sur le sommet : gardez-le dans le dos.", &[]));
            }
        }
        let Some((id, p, d)) = proie else {
            m.am.faune.garde += 1;
            // Personne depuis une demi-minute : il se recouche, et guerit.
            if m.am.faune.garde > 600 {
                if m.pos.distance(chez) < 2.0 {
                    (m.am.faune.phase, m.hp, m.am.faune.vie, m.am.faune.garde) = (DORT, m.max_hp(), m.max_hp(), 0);
                }
                return ((chez - m.pos).clamp_length_max(1.0) * 7.0, 0.1, None);
            }
            let a = self.srv.tick as f64 * 0.02;
            return (Vec3::new(a.sin() * 5.0, (chez.y + 14.0 - m.pos.y).clamp(-2.0, 2.0), a.cos() * 5.0), 0.1, None);
        };
        m.am.faune.garde = 0;
        let vise = p + Vec3::Y - m.pos;
        let vent = vent_du_sommet(self.srv.tick, chez);
        match m.am.faune.phase {
            // La bourrasque : ses ailes poussent tout dans le sens du vent.
            VAPEUR => {
                (m.am.faune.geste, m.am.faune.reste) = (geste::SOUFFLE, 3);
                if self.srv.tick % 8 == 0 {
                    for q in players.iter().filter(|q| !q.3 && q.1.distance(chez) < SOMMET) {
                        let accroupi = self.accroupi(q.0);
                        acts.push(Act::Send(ServerMsg::Particles { kind: 14, pos: (q.1 + Vec3::Y).to_array(), delta: [1.5, 0.6, 1.5], speed: 0.2, count: 10 }));
                        // Qui se tient au sol y resiste.
                        if !accroupi {
                            acts.push(Act::Hurt(q.0, 1.0, vent * 9.0 + Vec3::Y * 2.0, m.id));
                        }
                    }
                }
                if fini {
                    (m.am.faune.phase, m.am.faune.temps) = (CHERCHE, 80);
                }
                (Vec3::Y * (chez.y + 9.0 - m.pos.y).clamp(-2.0, 2.0), 0.1, Some(plat(vise)))
            }
            // Le plongeon : il vise la ou l'on etait ; esquive, il s'ecrase et reste a terre.
            FONCE => {
                let but = m.am.faune.but.map_or(p, |b| b.0);
                m.am.faune.geste = geste::PLANE;
                for q in players.iter().filter(|q| !q.3 && q.1.distance(m.pos) < 2.6) {
                    if m.am.faune.coup <= 0 {
                        m.am.faune.coup = 30;
                        acts.push(Act::Hurt(q.0, m.melee(), plat(q.1 - m.pos).normalize_or(Vec3::X) * 10.0 + Vec3::Y * 6.0, m.id));
                    }
                }
                if m.pos.distance(but) < 2.0 || m.pos.y < sol + 0.6 || fini {
                    m.am.faune.geste = 0;
                    self.sound(cell(m.pos), son::BETE, son::BETE_MARTEAU);
                    acts.push(Act::Send(ServerMsg::Particles { kind: 14, pos: m.pos.to_array(), delta: [2.0, 0.3, 2.0], speed: 0.08, count: 50 }));
                    (m.am.faune.phase, m.am.faune.temps) = (A_BOUT, 110);
                }
                ((but - m.pos).normalize_or_zero() * 17.0, 0.3, None)
            }
            A_BOUT => {
                (m.am.faune.geste, m.am.faune.reste) = (geste::EPUISE, 3);
                if fini {
                    (m.am.faune.phase, m.am.faune.temps) = (CHERCHE, 100);
                    return (Vec3::Y * 9.0, 0.5, None);
                }
                (Vec3::Y * (sol - m.pos.y).clamp(-8.0, 0.0), 0.4, None)
            }
            _ => {
                m.am.faune.geste = 0;
                if fini && d < 44.0 {
                    if self.rng.chance(0.35) {
                        (m.am.faune.phase, m.am.faune.temps) = (VAPEUR, 50);
                        self.sound(cell(m.pos), son::BETE, son::BETE_SOUFFLE);
                    } else if shared::path::sees(&self.srv.world, m.pos + Vec3::Y, p + Vec3::Y * 1.62) {
                        (m.am.faune.phase, m.am.faune.temps, m.am.faune.but) = (FONCE, 70, Some((p, 0)));
                        self.sound(cell(m.pos), son::BETE, son::BETE_CRI);
                    } else {
                        m.am.faune.temps = 30;
                    }
                }
                m.target = Some(id);
                // D'abord il sort de son antre, tout droit.
                if m.pos.y < chez.y + 7.0 && plat(m.pos - chez).length() < 8.0 {
                    return (plat(chez - m.pos) * 0.6 + Vec3::Y * 7.0, 0.3, None);
                }
                // D'un pic a l'autre : le grand cercle autour du sommet.
                let e = plat(m.pos - chez);
                let tour = Vec3::new(e.z, 0.0, -e.x).normalize_or(Vec3::X);
                let rentre = -e.normalize_or_zero() * ((e.length() - 17.0) * 0.4).clamp(-3.0, 6.0);
                ((tour * 7.0 + rentre).clamp_length_max(8.5) + Vec3::Y * (sol.max(p.y).max(chez.y) + 11.0 - m.pos.y).clamp(-3.0, 4.0), 0.1, None)
            }
        }
    }
}

impl Server {
    /// Ce que les deux boss font au monde autour d'eux : le vent du sommet, l'antre qui se remplit.
    pub(crate) fn tick_boss_des_alpes(&mut self) {
        let sommets: Vec<Vec3> = self.mobs.iter().filter(|m| m.skin == DRAGON_DU_PILATE && m.hp > 0.0 && m.am.faune.phase != DORT).filter_map(|m| m.am.faune.chez).collect();
        for chez in sommets {
            let vent = vent_du_sommet(self.tick, chez);
            // Une fleche tiree contre le vent tombe court ; dans son sens, elle file.
            for q in self.projs.iter_mut().filter(|q| q.owner.is_some() && q.planted.is_none() && q.pos.distance(chez) < SOMMET) {
                q.vel += vent * 26.0 * DT;
            }
            if self.tick % 6 == 0 {
                for (id, p) in self.presents().into_iter().filter(|x| x.1.distance(chez) < SOMMET) {
                    let (a, b) = (self.rng.d() * 12.0 - 6.0, self.rng.d() * 12.0 - 6.0);
                    if let Some(c) = self.clients.get(&id) {
                        // Sans nombre, la particule part toute droite : on voit ou va le vent.
                        c.send(ServerMsg::Particles { kind: 14, pos: [p.x + a, p.y + 1.0 + self.tick as f64 % 5.0 * 0.5, p.z + b], delta: vent.to_array().map(|v| v as f32), speed: 0.35, count: 0 });
                    }
                }
            }
        }
        if self.tick % 40 == 21 {
            self.coucher_le_dragon();
        }
    }

    /// Le dragon est dans son antre quand on en approche ; vaincu, il laisse la place vide huit jours.
    fn coucher_le_dragon(&mut self) {
        if self.rules.difficulty == shared::rules::PEACEFUL || self.mobs.iter().any(|m| m.skin == DRAGON_DU_PILATE) {
            return;
        }
        let seed = self.world.graine();
        for (_, p) in self.presents() {
            let Some(s) = shared::suisse::donjons::antre(seed, p.x as i32, p.z as i32) else { continue };
            let la = Vec3::new(s[0] as f64 + 0.5, s[1] as f64, s[2] as f64 + 0.5);
            if plat(p - la).length() > 40.0 || (p.y - la.y).abs() > 40.0 || self.vie.tunnels.get(&cle_de_l_antre(s)).is_some_and(|j| self.day < j + REPOS) || !self.fits(DRAGON_DU_PILATE, la) {
                continue;
            }
            self.spawn_mob(DRAGON_DU_PILATE, la, 0.0, mk::max_hp(DRAGON_DU_PILATE));
            if let Some(m) = self.mobs.last_mut() {
                (m.am.faune.phase, m.am.faune.chez) = (DORT, Some(la));
            }
            return;
        }
    }

    /// Le cor a crie son nom : le Rollibock sort de la glace.
    pub(crate) fn reveiller_le_rollibock(&mut self, id: u32) {
        let Some((dim, p)) = self.clients.get(&id).map(|c| (c.dim, Vec3::from(c.pos))) else { return };
        if dim != self.dim || dim != shared::terre::SUISSE || self.rules.difficulty == shared::rules::PEACEFUL || self.mobs.iter().any(|m| m.skin == ROLLIBOCK) {
            return;
        }
        if !sur_le_glacier(shared::gen::pays_at(self.world.graine(), p.x as i32, p.z as i32)) {
            return self.info(id, &dit("Le nom se perd dans la vallée. C'est au grand glacier qu'il faut le crier.", &[]));
        }
        let cle = cle_du_glacier(p);
        if self.vie.tunnels.get(&cle).is_some_and(|j| self.day < j + REPOS) {
            return self.info(id, &dit("Le glacier se tait. Le Rollibock n'y est plus, pour quelques jours.", &[]));
        }
        if !self.faire_paraitre(ROLLIBOCK, p, 14.0..26.0, 0.0) {
            return;
        }
        let la = self.mobs.last().map_or(p, |m| m.pos);
        self.sound(cell(la), son::BETE, son::BETE_GEANTE);
        self.broadcast(ServerMsg::Particles { kind: 74, pos: (la + Vec3::Y).to_array(), delta: [1.5, 1.0, 1.5], speed: 0.1, count: 90 }, None);
        for (q, _) in self.presents().into_iter().filter(|x| x.1.distance(la) < 64.0) {
            self.tell(q, &dit("Le glacier craque d'un bout à l'autre. Quelque chose de très grand a entendu son nom.", &[]), shared::proto::chat::INFO);
        }
    }

    /// La glace et la neige cedent autour de ce point : un trou de cinq blocs de large, trois de fond.
    pub(crate) fn crever_la_glace(&mut self, la: Vec3) {
        if !self.game.on(shared::gamerules::MOB_GRIEFING) {
            return;
        }
        let o = cell(la);
        for (x, z) in (-2..=2i32).flat_map(|x| (-2..=2i32).map(move |z| (x, z))).filter(|(x, z)| x * x + z * z <= 6) {
            for y in 1..=4 {
                let q = [o[0] + x, o[1] - y, o[2] + z];
                if self.world.get(q).is_some_and(|(b, _)| fragile(b)) {
                    self.world.set(q, AIR, 0);
                }
            }
        }
        self.sound(o, son::BETE, son::BETE_FEND);
    }

    /// Un boss des Alpes est tombe.
    pub(super) fn boss_des_alpes(&mut self, e: shared::mobs::Espece, at: Vec3) -> Option<(shared::items::Id, &'static str)> {
        let (objet, phrase, cle) = match e {
            ROLLIBOCK => (ap::CORNE_ROLLIBOCK, "Le Rollibock éclate comme un sérac. Il ne reste qu'une corne, si froide qu'elle fume.", cle_du_glacier(at)),
            DRAGON_DU_PILATE => {
                let s = shared::suisse::donjons::antre(self.world.graine(), at.x as i32, at.z as i32).unwrap_or(cell(at));
                (ap::PIERRE_DRAGON, "Le dragon se couche et devient rocher. Une goutte est tombée de sa gueule : une pierre tiède.", cle_de_l_antre(s))
            }
            _ => return None,
        };
        let jour = self.day;
        self.vie.tunnels.insert(cle, jour);
        Some((objet, phrase))
    }
}

/// La cle d'un glacier, d'un antre, dans la memoire du pays.
fn cle_du_glacier(p: Vec3) -> String {
    format!("rollibock {} {}", p.x as i32 >> 9, p.z as i32 >> 9)
}

fn cle_de_l_antre(s: [i32; 3]) -> String {
    format!("dragon {} {}", s[0] >> 7, s[2] >> 7)
}

/// Ce que le Rollibock casse : la glace et la neige, jamais la pierre ni ce qu'on batit avec.
fn fragile(b: B) -> bool {
    matches!(b, SNOW_LAYER | SNOW_BLOCK | ap::PONT_NEIGE | ap::GLACE_GLACIER) || shared::suisse::montagne::glace(b)
}
