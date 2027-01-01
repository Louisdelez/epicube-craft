//! Les betes sauvages des USA (lots V10 a V14) : ce que chacune fait de plus que fuir et brouter (voir
//! `shared::usa::betes` pour leurs chiffres, `shared::usa::faune` pour leur caractere et leur climat).
//!
//! - Elles fuient qui approche sans s'accroupir ni tendre ce qu'elles aiment. Celles qu'il ne faut pas approcher
//!   previennent ou chargent : l'orignal, le grizzly, une mere pres de son petit, le puma la nuit (il s'arrete si on le
//!   regarde en face), l'alligator dans l'eau, le crotale apres sa sonnette.
//! - Les chasseurs ne chassent que quand ils ont faim, toutes les cinq minutes au plus.
//! - Le raton vide, la nuit, un coffre sur lequel rien n'est pose ; il garde ce qu'il a pris une minute.
//! - L'opossum fait le mort, la moufette leve la queue puis asperge, le chien de prairie se dresse et siffle, le tatou
//!   saute, la tortue rentre dans sa carapace, la loutre casse ses coquillages sur son ventre.
//! - Le castor barre les cours d'eau etroits, un morceau toutes les dix secondes.
use super::*;
use shared::apport::BARRAGE;
use shared::usa::betes::*;
use shared::usa::faune::{self as carac, *};

type Joueur = (u32, Vec3, Option<shared::items::Id>, bool);

/// Les betes de pays en vie, une fois par tick : (numero, espece, ou, petite).
pub(crate) type Voisines = Vec<(u32, shared::mobs::Espece, Vec3, bool)>;

/// Ce que fait une bete sauvage.
#[derive(Clone, Copy, Default, Debug)]
pub(crate) struct Faune {
    /// Son geste (`shared::usa::faune::geste`), ce que les joueurs en ont vu, et ce qu'il en reste en ticks.
    pub(crate) geste: i16,
    pub(super) vu: i16,
    pub(crate) reste: i32,
    /// Avant de recommencer ce qu'elle fait de particulier.
    pub(crate) repos: i32,
    /// Le joueur qu'elle charge, et pour combien de ticks.
    pub(crate) proie: Option<(u32, i32)>,
    /// La bete qu'elle chasse, et pour combien de ticks ; puis le temps d'avoir faim.
    pub(super) chasse: Option<(u32, i32)>,
    pub(super) repue: i32,
    /// Ou va celle qui nage ou qui vole, et pour combien de ticks.
    pub(crate) but: Option<(Vec3, i32)>,
    /// Les PV du tour d'avant.
    pub(super) vie: f64,
    /// Un chien a sa tache (voir `suisse_faune`) : tant que ce n'est pas nul, il ne suit pas son maitre.
    pub(crate) mene: i32,
    pub(super) coup: i32,
    /// Ce que le raton a pris, et depuis quand.
    pub(crate) vol: Option<Stack>,
    pub(crate) garde: i32,
    /// Sa derniere place, pour savoir si elle est coincee.
    pub(super) bloquee: i32,
    /// Les boss et l'automate (voir `boss_usa`) : ce qu'il fait, pour combien de ticks, et l'endroit qu'il garde.
    pub(crate) phase: u8,
    pub(crate) temps: i32,
    pub(crate) chez: Option<Vec3>,
}
crate::coutures::suit!(Faune: but, chez);

/// L'etat montre aux joueurs.
pub(super) fn shown_state(m: &Mob) -> Option<i16> {
    carac::sauvage(m.skin).then_some(m.am.faune.geste)
}

fn plat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}

impl Server {
    /// Le raton `id` vole dans ce coffre : une chose qui se mange, s'il y en a.
    pub(crate) fn raton_vole(&mut self, id: u32, t: [i32; 3]) -> bool {
        if !self.game.on(shared::gamerules::MOB_GRIEFING) || self.coffre_couvert(t) {
            return false;
        }
        let Some(slots) = self.world.chests.get_mut(&t) else { return false };
        let Some(case) = slots.iter_mut().find(|s| s.is_some_and(|s| items::food(s.id).is_some())) else { return false };
        let Some(pris) = *case else { return false };
        *case = (pris.n > 1).then_some(Stack { n: pris.n - 1, ..pris });
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
            (m.am.faune.vol, m.am.faune.garde, m.am.faune.repos) = (Some(Stack { n: 1, ..pris }), 1200, 2400);
            m.panic = 4.0;
            m.flee_from = Vec3::new(t[0] as f64 + 0.5, t[1] as f64, t[2] as f64 + 0.5);
        }
        self.sound(t, shared::proto::sound::CHEST_OPEN, 0);
        true
    }

    /// Un coffre bien ferme : quelque chose est pose dessus.
    fn coffre_couvert(&self, t: [i32; 3]) -> bool {
        self.world.get([t[0], t[1] + 1, t[2]]).is_some_and(|(b, m)| blocks::solid(b, m))
    }

    /// La moufette asperge : la nausee et les yeux qui piquent pour qui est pres, et les betes s'en vont.
    pub(crate) fn asperge(&mut self, id: u32, p: Vec3) {
        let la: Vec<u32> = self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.dim == self.dim && c.mode != shared::rules::CREATIVE && c.mode != shared::rules::SPECTATOR && c.loin_de(p) < 5.0).map(|(id, _)| *id).collect();
        for who in la {
            self.give_effect(who, shared::effects::Effect::new(shared::effects::NAUSEA, 0, 240));
            self.give_effect(who, shared::effects::Effect::new(shared::effects::BLINDNESS, 0, 50));
        }
        for m in self.mobs.iter_mut().filter(|m| m.id != id && m.pos.distance(p) < 7.0 && m.seat.is_none()) {
            (m.target, m.flee_from) = (None, p);
            if !mk::hostile(m.kind) {
                m.panic = 5.0;
            }
        }
    }

    /// Le barrage qu'un castor batit pres de `p` : le morceau suivant, le plus bas d'abord, en travers du cours d'eau.
    pub(crate) fn chantier_du_castor(&self, p: Vec3) -> Option<[i32; 3]> {
        let o = cell(p);
        let eau = |q: [i32; 3]| self.world.get(q).is_some_and(|(b, _)| b == WATER);
        let haut = (-1..=3).map(|d| o[1] + d).rev().find(|y| eau([o[0], *y, o[2]]) && self.world.get([o[0], y + 1, o[2]]).is_some_and(|(b, _)| b == AIR))?;
        // Un barrage a la fois : il finit celui qui est commence, sinon il en ouvre un la ou l'eau est etroite.
        let mut lignes = Vec::new();
        for d in [[1, 0], [0, 1]] {
            for decale in -6..=6 {
                let (x, z) = (o[0] + d[1] * decale, o[2] + d[0] * decale);
                let cote = |s: i32| (0..=LARGE).find(|k| !matches!(self.world.get([x + d[0] * k * s, haut, z + d[1] * k * s]), Some((WATER | BARRAGE, _))));
                let (Some(a), Some(b)) = (cote(-1), cote(1)) else { continue };
                if a + b < 2 || a + b > LARGE {
                    continue;
                }
                let cases: Vec<[i32; 2]> = (1 - a..b).map(|k| [x + d[0] * k, z + d[1] * k]).collect();
                let mut manque = Vec::new();
                let mut pose = 0;
                for [x, z] in cases {
                    for y in haut - 5..=haut {
                        match self.world.get([x, y, z]) {
                            Some((WATER, _)) => manque.push([x, y, z]),
                            Some((BARRAGE, _)) => pose += 1,
                            _ => {}
                        }
                    }
                    if eau([x, haut - 5, z]) {
                        manque.clear();
                        break;
                    }
                }
                if !manque.is_empty() {
                    lignes.push((pose == 0, a + b, decale.abs(), manque));
                }
            }
        }
        // Un barrage fini tout pres suffit a sa famille.
        let commence = lignes.iter().any(|l| !l.0);
        if !commence && (-12..=12).any(|x| (-12..=12).any(|z| self.world.get([o[0] + x, haut, o[2] + z]).is_some_and(|(b, _)| b == BARRAGE))) {
            return None;
        }
        let (_, _, _, mut manque) = lignes.into_iter().min_by_key(|l| (l.0, l.1, l.2))?;
        manque.sort_by_key(|q| q[1]);
        manque.first().copied()
    }
}

/// Un castor ne barre que les eaux etroites.
const LARGE: i32 = 11;

impl crate::tour::Tour<'_> {
    /// Ce qui vaut pour toutes : le geste en cours, et ce que les joueurs en voient.
    pub(super) fn faune_tour(&mut self, m: &mut Mob, acts: &mut Vec<Act>) {
        if !carac::sauvage(m.skin) {
            return;
        }
        let f = &mut m.am.faune;
        f.repos -= 1;
        f.coup -= 1;
        f.repue -= 1;
        f.reste -= 1;
        f.mene -= 1;
        if f.reste <= 0 && f.geste != geste::PLANE {
            f.geste = 0;
        }
        if f.vol.is_some() {
            f.garde -= 1;
            if f.garde <= 0 {
                f.vol = None;
            }
        }
        if f.geste != f.vu {
            f.vu = f.geste;
            acts.push(Act::Send(ServerMsg::MobState { id: m.id, state: f.geste, metier: 0 }));
        }
    }

    pub(super) fn accroupi(&self, id: u32) -> bool {
        self.srv.clients.get(&id).is_some_and(|c| c.sneaking)
    }

    /// Ce joueur regarde-t-il par la ?
    pub(super) fn regarde(&self, id: u32, la: Vec3) -> bool {
        self.srv.clients.get(&id).is_some_and(|c| {
            let vers = plat(la - Vec3::from(c.pos)).normalize_or_zero();
            vers.dot(Vec3::new(c.yaw.sin(), 0.0, c.yaw.cos())) > 0.85
        })
    }

    /// Le plus proche des joueurs qu'elle peut craindre : qui, ou, a quelle distance, et s'il tend ce qu'elle mange.
    pub(super) fn pres(&self, m: &Mob, players: &[Joueur]) -> Option<(u32, Vec3, f64, bool)> {
        let p = players.iter().filter(|p| !p.3).min_by(|a, b| a.1.distance(m.pos).total_cmp(&b.1.distance(m.pos)))?;
        Some((p.0, p.1, p.1.distance(m.pos), p.2.is_some_and(|h| mk::tempts(m.skin, h))))
    }

    /// Frappee, qui l'a frappee ; sinon, qui elle charge d'elle-meme.
    fn humeur(&mut self, m: &mut Mob, pres: Option<(u32, Vec3, f64, bool)>, voisines: &Voisines, day: bool) {
        let c = carac::de(m.skin);
        let frappee = m.hp < m.am.faune.vie;
        m.am.faune.vie = m.hp;
        if m.age < 0.0 || self.srv.rules.difficulty == shared::rules::PEACEFUL || m.am.faune.proie.is_some() {
            return;
        }
        if frappee && c.riposte {
            let qui = m.slayer.map(|s| s.0).or(pres.filter(|p| p.2 < 8.0).map(|p| p.0));
            m.am.faune.proie = qui.map(|q| (q, 200));
            return;
        }
        let Some((id, p, d, tend)) = pres else { return };
        if tend || m.pet.kept || m.love > 0.0 || m.am.faune.repos > 0 {
            return;
        }
        // Une mere ne laisse pas approcher de son petit.
        let mere = c.riposte && d < 12.0 && voisines.iter().any(|v| v.1 == m.skin && v.3 && v.2.distance(m.pos) < 12.0 && v.2.distance(p) < 8.0);
        let portee = if mere { 12.0 } else if c.nuit && day { 0.0 } else { c.approche };
        let portee = if self.accroupi(id) { portee * 0.5 } else { portee };
        if d < portee && (p.y - m.pos.y).abs() < 5.0 {
            m.am.faune.proie = Some((id, 160));
            let at = cell(m.pos);
            self.sound(at, shared::proto::sound::BETE, shared::proto::sound::BETE_GRONDE);
        }
    }

    /// Le coup qu'elle porte a un joueur qu'elle touche. Vrai : il a porte.
    pub(super) fn mord(&mut self, m: &mut Mob, id: u32, p: Vec3, acts: &mut Vec<Act>) -> bool {
        let (hw, h) = m.dims();
        let d = plat(p - m.pos);
        if m.am.faune.coup > 0 || d.length() > hw + 1.0 || p.y - m.pos.y > h + 0.8 || m.pos.y - p.y > 2.0 {
            return false;
        }
        let c = carac::de(m.skin);
        let dir = d.normalize_or_zero();
        acts.push(Act::Hurt(id, m.melee(), dir * c.recul + Vec3::Y * c.recul * 0.5, m.id));
        m.am.faune.coup = 20;
        if c.une_fois {
            (m.am.faune.proie, m.am.faune.repos) = (None, 100);
        }
        if m.skin == CROTALE {
            self.plus(move |s| s.give_effect(id, shared::effects::Effect::new(shared::effects::POISON, 0, 140)));
        }
        true
    }

    /// La bete qu'elle chasse, si elle a faim : ou aller. Elle la tue d'un coup de dents ou deux.
    fn chasse(&mut self, m: &mut Mob, voisines: &Voisines, acts: &mut Vec<Act>) -> Option<Vec3> {
        let c = carac::de(m.skin);
        if c.chasse.is_empty() || m.age < 0.0 || m.pet.kept {
            return None;
        }
        if let Some((id, t)) = m.am.faune.chasse {
            let Some(v) = voisines.iter().find(|v| v.0 == id && t > 0) else {
                (m.am.faune.chasse, m.am.faune.repue) = (None, 6000);
                return None;
            };
            m.am.faune.chasse = Some((id, t - 1));
            let d = v.2 - m.pos;
            if d.length() < m.dims().0 + 0.9 && m.am.faune.coup <= 0 {
                m.am.faune.coup = 15;
                acts.push(Act::Bite(id, m.melee().max(4.0), d.normalize_or_zero(), m.id));
            }
            return Some(v.2);
        }
        if m.am.faune.repue > 0 || !(self.srv.tick + m.id as u64).is_multiple_of(40) {
            return None;
        }
        m.am.faune.chasse = voisines.iter().filter(|v| c.chasse.contains(&v.1) && v.2.distance(m.pos) < 16.0).min_by(|a, b| a.2.distance(m.pos).total_cmp(&b.2.distance(m.pos))).map(|v| (v.0, 240));
        if m.am.faune.chasse.is_none() {
            m.am.faune.repue = 200;
        }
        None
    }

    /// Celles qui marchent. Rien : elle broute, s'accouple, suit, flane comme un autre animal.
    pub(super) fn faune_step(&mut self, m: &mut Mob, players: &[Joueur], voisines: &Voisines, speed: f64, day: bool, paths: &mut u32, acts: &mut Vec<Act>) -> Option<(Vec3, Option<Vec3>)> {
        if m.seat.is_some() || m.leash.head.is_some() {
            return None;
        }
        let c = carac::de(m.skin);
        let pres = self.pres(m, players);
        let frappee = m.hp < m.am.faune.vie;
        let tend = pres.is_some_and(|p| p.3);
        let approche = |d: f64| pres.filter(|p| p.2 < d && !p.3);
        let immobile = Some((Vec3::ZERO, None));
        self.humeur(m, pres, voisines, day);
        let son = |s: &mut Self, m: &Mob, k: u8| s.sound(cell(m.pos), shared::proto::sound::BETE, k);
        // Les betes des autres pays ont leurs facons a elles.
        if let Some(w) = self.faune_suisse(m, players, voisines, speed, paths, acts) {
            return Some(w);
        }
        match m.skin {
            OPOSSUM => {
                if m.am.faune.geste == geste::COUCHE {
                    m.panic = 0.0;
                    return immobile;
                }
                if (frappee || approche(3.5).is_some_and(|p| !self.accroupi(p.0))) && m.am.faune.repos <= 0 {
                    (m.am.faune.geste, m.am.faune.reste, m.am.faune.repos, m.panic) = (geste::COUCHE, 180, 700, 0.0);
                    return immobile;
                }
            }
            MOUFETTE => {
                if m.am.faune.geste == geste::QUEUE {
                    m.panic = 0.0;
                    let dos = pres.map(|p| plat(m.pos - p.1).normalize_or_zero());
                    if m.am.faune.reste == 1 || frappee {
                        (m.am.faune.geste, m.am.faune.reste, m.am.faune.repos) = (geste::NUAGE, 30, 500);
                        if approche(5.5).is_some() {
                            son(self, m, shared::proto::sound::BETE_JET);
                            let (id, p) = (m.id, m.pos);
                            self.plus(move |s| s.asperge(id, p));
                        } else {
                            m.am.faune.geste = 0;
                        }
                    }
                    return Some((Vec3::ZERO, dos));
                }
                if (frappee || approche(3.5).is_some_and(|p| !self.accroupi(p.0))) && m.am.faune.repos <= 0 && !m.pet.kept {
                    (m.am.faune.geste, m.am.faune.reste, m.panic) = (geste::QUEUE, if frappee { 2 } else { 36 }, 0.0);
                    return immobile;
                }
            }
            CROTALE => {
                if let Some((id, p, d, _)) = approche(5.5).filter(|p| !m.pet.kept && (p.1.y - m.pos.y).abs() < 3.0) {
                    let face = Some(plat(p - m.pos).normalize_or_zero());
                    if m.am.faune.geste != geste::QUEUE {
                        m.am.faune.garde = 0;
                    }
                    (m.am.faune.geste, m.am.faune.reste, m.panic) = (geste::QUEUE, 10, 0.0);
                    m.am.faune.garde += 1;
                    if m.am.faune.garde % 14 == 1 {
                        son(self, m, shared::proto::sound::BETE_SONNETTE);
                    }
                    // Il a prevenu : qui reste trop pres est mordu.
                    if (d < 1.9 && m.am.faune.garde > 30 || frappee) && m.am.faune.coup <= 0 && self.srv.rules.difficulty != shared::rules::PEACEFUL && self.mord(m, id, p, acts) {
                        m.am.faune.coup = 50;
                    }
                    return Some((Vec3::ZERO, face));
                }
            }
            CHIEN_DE_PRAIRIE => {
                if let Some(p) = approche(13.0).filter(|p| p.2 > 6.0 && !self.accroupi(p.0)) {
                    if m.am.faune.repos <= 0 {
                        son(self, m, shared::proto::sound::BETE_SIFFLE);
                        m.am.faune.repos = 160;
                    }
                    (m.am.faune.geste, m.am.faune.reste) = (geste::DRESSE, 20);
                    return Some((Vec3::ZERO, Some(plat(p.1 - m.pos).normalize_or_zero())));
                }
                if m.am.faune.geste == geste::DRESSE && approche(6.0).is_none() {
                    return immobile;
                }
                if self.rng.range(0, 500) == 0 {
                    (m.am.faune.geste, m.am.faune.reste) = (geste::DRESSE, 80);
                }
            }
            TATOU if (frappee || approche(3.5).is_some_and(|p| !self.accroupi(p.0))) && m.on_ground && m.am.faune.repos <= 0 => {
                // Surpris, il saute a la verticale, puis detale.
                m.vel.y = super::BOND;
                m.am.faune.repos = 120;
                m.panic = 3.0;
                m.flee_from = pres.map_or(m.pos, |p| p.1);
                return immobile;
            }
            TORTUE_DU_DESERT => {
                if frappee || approche(2.6).is_some_and(|p| !self.accroupi(p.0)) {
                    (m.am.faune.geste, m.am.faune.reste) = (geste::RENTRE, 60);
                }
                if m.am.faune.geste == geste::RENTRE {
                    m.panic = 0.0;
                    return immobile;
                }
            }
            RATON if !day && m.am.faune.repos <= 0 && m.am.faune.vol.is_none() && m.age >= 0.0 && m.panic <= 0.0 => {
                if let Some(w) = self.raton_fouille(m, speed, paths) {
                    return Some(w);
                }
            }
            _ => {}
        }
        // Elle charge.
        if let Some((id, t)) = m.am.faune.proie {
            m.panic = 0.0;
            let Some(p) = players.iter().find(|p| p.0 == id && !p.3 && t > 0 && p.1.distance(m.pos) < 24.0) else {
                (m.am.faune.proie, m.am.faune.repos) = (None, 100);
                return None;
            };
            m.am.faune.proie = Some((id, t - 1));
            let dir = plat(p.1 - m.pos).normalize_or_zero();
            // Le puma qu'on regarde en face n'ose pas.
            if m.skin == PUMA && p.1.distance(m.pos) > 3.0 && self.regarde(id, m.pos) {
                return Some((Vec3::ZERO, Some(dir)));
            }
            if self.mord(m, id, p.1, acts) && m.skin == OURS_NOIR {
                (m.am.faune.geste, m.am.faune.reste) = (geste::DRESSE, 14);
            }
            let vite = speed * mk::pace(c.charge);
            let w = if p.1.distance(m.pos) > 6.0 { steer(&self.srv.world, m, p.1, vite, self.srv.rules.difficulty, &mut self.rng, paths) } else { dir * vite };
            return Some((w, Some(dir)));
        }
        if m.panic > 0.0 || m.love > 0.0 {
            return None;
        }
        // Elle chasse.
        if let Some(la) = self.chasse(m, voisines, acts) {
            let dir = plat(la - m.pos).normalize_or_zero();
            return Some((dir * speed * mk::pace(c.charge), Some(dir)));
        }
        // Elle s'en va.
        if c.fuite > 0.0 && !tend && !m.pet.kept {
            if let Some((id, p, d, _)) = pres {
                let portee = if self.accroupi(id) { c.fuite * 0.4 } else { c.fuite };
                if d < portee {
                    let dir = plat(m.pos - p).normalize_or_zero();
                    return Some((dir * speed * mk::pace(1.7), Some(dir)));
                }
            }
        }
        None
    }

    /// Le raton va au coffre mal ferme le plus proche, et y prend de quoi manger.
    fn raton_fouille(&mut self, m: &mut Mob, speed: f64, paths: &mut u32) -> Option<(Vec3, Option<Vec3>)> {
        let milieu = |t: [i32; 3]| Vec3::new(t[0] as f64 + 0.5, t[1] as f64, t[2] as f64 + 0.5);
        if m.am.faune.but.is_none() {
            if !(self.srv.tick + m.id as u64).is_multiple_of(60) || !self.srv.game.on(shared::gamerules::MOB_GRIEFING) {
                return None;
            }
            let t = self
                .srv
                .world
                .chests
                .iter()
                .filter(|(t, s)| milieu(**t).distance(m.pos) < 14.0 && (t[1] as f64 - m.pos.y).abs() < 3.0 && s.iter().flatten().any(|s| items::food(s.id).is_some()) && !self.srv.coffre_couvert(**t))
                .min_by(|a, b| milieu(*a.0).distance(m.pos).total_cmp(&milieu(*b.0).distance(m.pos)))
                .map(|(t, _)| *t)?;
            m.am.faune.but = Some((milieu(t), 400));
        }
        let (la, t) = m.am.faune.but?;
        m.am.faune.but = (t > 0).then_some((la, t - 1));
        if plat(la - m.pos).length() < 1.5 && (la.y - m.pos.y).abs() < 2.0 {
            m.am.faune.but = None;
            m.am.faune.repos = 200;
            let (id, t) = (m.id, cell(la));
            self.plus(move |s| {
                s.raton_vole(id, t);
            });
            return Some((Vec3::ZERO, Some(plat(la - m.pos).normalize_or_zero())));
        }
        let w = steer(&self.srv.world, m, la, speed, self.srv.rules.difficulty, &mut self.rng, paths);
        Some((w, Some(plat(la - m.pos).normalize_or_zero())))
    }

    /// Celles qui nagent, et celles qui vont de l'eau a la rive : leur corps est mene ici.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn nage_step(&mut self, m: &mut Mob, players: &[Joueur], voisines: &Voisines, lovers: &[(u32, shared::mobs::Espece, Vec3)], day: bool, acts: &mut Vec<Act>) {
        let c = carac::de(m.skin);
        let (nage, marche) = c.allure;
        let k = if m.age < 0.0 { 0.5 } else { 1.0 };
        let (hw, h) = (m.dims().0 * k, m.dims().1 * k);
        let eau = |w: &World, p: Vec3| w.water(cell(p));
        let mouillee = eau(&self.srv.world, m.pos + Vec3::Y * (h * 0.4));
        let pres = self.pres(m, players);
        let frappee = m.hp < m.am.faune.vie;
        self.humeur(m, pres.filter(|p| marche > 0.0 || eau(&self.srv.world, p.1)), voisines, day);
        m.panic = (m.panic - DT).max(0.0);
        m.love = (m.love - DT).max(0.0);
        // Ce qu'elle veut, par ordre : mordre, fuir, son partenaire, qui lui tend a manger, sa proie, flaner.
        let mut vite = 1.0;
        let mut la = None;
        if let Some((id, t)) = m.am.faune.proie {
            match players.iter().find(|p| p.0 == id && !p.3 && t > 0 && p.1.distance(m.pos) < 16.0) {
                Some(p) => {
                    m.am.faune.proie = Some((id, t - 1));
                    self.mord(m, id, p.1, acts);
                    (la, vite) = (Some(p.1), c.charge);
                }
                None => (m.am.faune.proie, m.am.faune.repos) = (None, 160),
            }
        }
        if la.is_none() && (frappee || m.panic > 0.0) {
            if frappee && m.panic <= 0.0 {
                m.panic = 4.0;
            }
            let d = plat(m.pos - m.flee_from).normalize_or(Vec3::X);
            (la, vite) = (Some(m.pos + d * 6.0 - Vec3::Y * if mouillee { 1.0 } else { 0.0 }), 1.8);
            m.am.faune.geste = 0;
        }
        if la.is_none() && m.love > 0.0 {
            la = lovers.iter().filter(|l| l.0 != m.id && l.1 == m.skin && l.2.distance(m.pos) < 12.0).map(|l| l.2).next();
        }
        if la.is_none() {
            la = pres.filter(|p| p.3 && p.2 < 10.0 && p.2 > hw + 1.2).map(|p| p.1);
        }
        if la.is_none() {
            la = self.chasse(m, voisines, acts).inspect(|_| vite = 1.5);
        }
        if la.is_none() && m.am.faune.geste == geste::DOS {
            // La loutre flotte et casse son coquillage.
            if m.am.faune.reste % 24 == 0 {
                self.sound(cell(m.pos), shared::proto::sound::BETE, shared::proto::sound::BETE_COQUILLAGE);
            }
        } else if la.is_none() {
            la = self.but_de_nage(m, mouillee, h, marche);
        }
        self.metier_de_l_eau(m, mouillee, h, acts);
        // Le corps : dans l'eau il va ou il veut, celui qui marche au fond reste au fond ; dehors, il marche, et monte
        // sur la rive.
        let mut veut = Vec3::ZERO;
        if let Some(la) = la {
            let d = la - m.pos;
            let dir = if mouillee && !c.fond { d.normalize_or_zero() } else { plat(d).normalize_or_zero() };
            let pas = if mouillee { nage } else { marche };
            if d.length() > 0.6 {
                veut = dir * pas * vite;
            }
        }
        let cales = m.vel;
        if mouillee {
            if c.fond {
                veut.y = -2.0;
            } else if la.is_none() {
                // Au repos, elle flotte a la surface.
                let dessus = eau(&self.srv.world, m.pos + Vec3::Y * (h * 0.75));
                veut.y = if dessus { 0.8 } else { -0.2 };
            }
            m.vel += (veut - m.vel) * 0.16;
            m.burn_t = 0.0;
            m.fire = 0;
        } else {
            m.vel.x += (veut.x - m.vel.x) * 0.3;
            m.vel.z += (veut.z - m.vel.z) * 0.3;
            m.vel.y = (m.vel.y - shared::physics::G * DT).max(-50.0);
            if marche == 0.0 && m.on_ground && (self.srv.tick + m.id as u64).is_multiple_of(40) {
                // Echouee : elle souffre, et se debat.
                m.hp -= 1.0;
                m.vel.y = 2.4;
                acts.push(Act::Send(ServerMsg::MobHurt { id: m.id }));
            }
        }
        let r = move_body(&self.srv.world, &mut m.pos, &mut m.vel, hw, h, 0.6, DT);
        m.on_ground = r.on_ground;
        if r.hit_wall && veut.length_squared() > 0.01 {
            m.am.faune.bloquee += 1;
            if marche > 0.0 && (mouillee || r.on_ground) {
                // (De l'eau, elle ne se hisse que sur une rive basse : soixante centimetres.)
                m.vel = Vec3::new(cales.x, if mouillee { 3.5 } else { super::BOND }, cales.z);
            }
            if m.am.faune.bloquee > 40 {
                (m.am.faune.but, m.am.faune.bloquee) = (None, 0);
            }
        }
        if plat(m.vel).length() > 0.15 && m.am.faune.geste != geste::DOS {
            let goal = m.vel.x.atan2(m.vel.z);
            let tourne = (goal - m.yaw + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
            m.yaw += tourne * 0.2;
        }
    }

    /// Ou flaner : dans l'eau, ou sur la rive pour celles qui en sortent, jamais loin de l'eau.
    fn but_de_nage(&mut self, m: &mut Mob, mouillee: bool, h: f64, marche: f64) -> Option<Vec3> {
        let c = carac::de(m.skin);
        if let Some((la, t)) = m.am.faune.but {
            m.am.faune.but = (t > 0 && plat(la - m.pos).length() > 0.8).then_some((la, t - 1));
            return Some(la);
        }
        // Un temps de repos entre deux promenades, plus long sur la rive.
        if self.rng.range(0, if mouillee { 30 } else { 90 }) != 0 {
            return None;
        }
        let sec = marche > 0.0 && self.rng.chance(c.rive);
        let o = cell(m.pos);
        let r = c.loin;
        for _ in 0..8 {
            let (x, z) = (o[0] + self.rng.range(-r, r + 1), o[2] + self.rng.range(-r, r + 1));
            let w = &self.srv.world;
            if sec {
                let Some(y) = (-3..=3).map(|d| o[1] + d).find(|y| w.get([x, y - 1, z]).is_some_and(|(b, bm)| blocks::solid(b, bm)) && w.get([x, *y, z]).is_some_and(|(b, _)| b != WATER && !blocks::opaque(b))) else { continue };
                if (-4..=4).any(|a| (-4..=4).any(|b| w.water([x + a, y - 1, z + b]))) {
                    m.am.faune.but = Some((Vec3::new(x as f64 + 0.5, y as f64, z as f64 + 0.5), 240));
                    break;
                }
                continue;
            }
            let Some(haut) = (-6..=6).rev().map(|d| o[1] + d).find(|y| w.water([x, *y, z])) else { continue };
            let bas = (0..24).take_while(|k| w.water([x, haut - k, z])).count() as i32;
            if (bas as f64) < h.min(3.0) {
                continue;
            }
            let y = match c.niveau {
                Niveau::Surface => haut as f64 + 0.85 - h * 0.7,
                Niveau::Fond => (haut - bas + 1) as f64,
                Niveau::Entre => (haut - self.rng.range(0, bas.max(1))) as f64 - h * 0.3,
            };
            m.am.faune.but = Some((Vec3::new(x as f64 + 0.5, y, z as f64 + 0.5), 300));
            break;
        }
        m.am.faune.but.map(|b| b.0)
    }

    /// Ce que font dans l'eau la loutre, la baleine, le castor.
    fn metier_de_l_eau(&mut self, m: &mut Mob, mouillee: bool, h: f64, acts: &mut Vec<Act>) {
        let libre = m.panic <= 0.0 && m.am.faune.proie.is_none() && m.age >= 0.0 && m.am.faune.repos <= 0;
        if !libre || !mouillee {
            return;
        }
        let dehors = self.srv.world.get(cell(m.pos + Vec3::Y * (h + 0.5))).is_some_and(|(b, _)| b == AIR);
        match m.skin {
            LOUTRE if dehors && self.rng.range(0, 300) == 0 => {
                (m.am.faune.geste, m.am.faune.reste, m.am.faune.repos, m.am.faune.but) = (geste::DOS, 260, 900, None);
            }
            BALEINE => {
                // Toutes les minutes, elle monte souffler ; une fois sur quatre, elle saute.
                if !dehors {
                    let o = cell(m.pos);
                    if let Some(haut) = (0..40).map(|k| o[1] + k).find(|y| !self.srv.world.water([o[0], *y, o[2]])) {
                        m.am.faune.but = Some((Vec3::new(m.pos.x + m.yaw.sin() * 4.0, haut as f64 - h * 0.8, m.pos.z + m.yaw.cos() * 4.0), 100));
                    }
                    return;
                }
                (m.am.faune.geste, m.am.faune.reste, m.am.faune.repos, m.am.faune.but) = (geste::SOUFFLE, 50, 1200, None);
                self.sound(cell(m.pos), shared::proto::sound::BETE, shared::proto::sound::BETE_SOUFFLE);
                if self.rng.range(0, 4) == 0 {
                    // (Une baleine a bosse sort de l'eau a huit metres par seconde.)
                    m.vel = Vec3::new(m.yaw.sin() * 4.0, 8.0, m.yaw.cos() * 4.0);
                }
            }
            CASTOR if (self.srv.tick + m.id as u64).is_multiple_of(200) && self.srv.game.on(shared::gamerules::MOB_GRIEFING) => {
                if let Some(q) = self.srv.chantier_du_castor(m.pos) {
                    let ici = cell(m.pos);
                    self.sound(ici, shared::proto::sound::BETE, shared::proto::sound::BETE_RONGE);
                    self.plus(move |s| {
                        if s.world.get(q).is_some_and(|(b, _)| b == WATER) {
                            s.world.set(q, BARRAGE, 0);
                        }
                    });
                } else {
                    m.am.faune.repos = 1200;
                }
            }
            _ => {}
        }
        let _ = acts;
    }

    /// Celles qui volent : la luciole, le monarque, le colibri, le pygargue, le condor.
    pub(super) fn vol_step(&mut self, m: &mut Mob, players: &[Joueur], voisines: &Voisines, day: bool, acts: &mut Vec<Act>) {
        if carac::legende(m.skin) {
            return self.legende_vole(m, players, day, acts);
        }
        let (hw, h) = m.dims();
        // A l'aube les lucioles s'eteignent, au soir les papillons se posent.
        if m.skin == LUCIOLE && day && !m.pet.kept && self.rng.range(0, 60) == 0 {
            m.dead = true;
            return;
        }
        m.panic = (m.panic - DT).max(0.0);
        m.love = (m.love - DT).max(0.0);
        let c = cell(m.pos);
        let sol = self.srv.world.column_find(c[0], c[2], |b, _| b == WATER || blocks::solid(b, 0)).map_or(m.pos.y - 8.0, |y| y as f64 + 1.0);
        let t = self.srv.tick as f64 * DT;
        let phase = m.id as f64 * 2.399;
        let veut = match m.skin {
            LUCIOLE => {
                let a = phase + (t * 0.25).floor() * 1.7 + (t * 0.7 + phase).sin();
                Vec3::new(a.sin() * 0.7, (sol + 1.4 + (t * 0.6 + phase).sin() - m.pos.y).clamp(-0.8, 0.8), a.cos() * 0.7)
            }
            MONARQUE => {
                if !day {
                    // La nuit, ils dorment poses.
                    Vec3::new(0.0, if m.pos.y > sol + 0.1 { -1.0 } else { 0.0 }, 0.0)
                } else {
                    let cap = amerique::cap(self.srv.day, m.pos);
                    let bat = (t * 2.3 + phase).sin();
                    Vec3::new(cap.x * 1.6 + bat * 0.8, (sol + 2.2 + (t * 0.5 + phase).sin() * 1.2 - m.pos.y).clamp(-1.0, 1.0) + (t * 5.0 + phase).sin() * 0.8, cap.z * 1.6 + bat.cos() * 0.5)
                }
            }
            _ if carac::butineuse(m.skin) => self.colibri(m, sol),
            _ => self.plane(m, voisines, sol, acts),
        };
        // Qui approche les fait partir.
        let peur = self.pres(m, players).filter(|p| !p.3 && p.2 < 3.0 && !self.accroupi(p.0) && m.skin != LUCIOLE);
        let veut = match peur {
            Some(p) => plat(m.pos - p.1).normalize_or_zero() * 5.0 + Vec3::Y * 2.5,
            None => veut,
        };
        let vif = match m.skin {
            COLIBRI => 0.4,
            PYGARGUE | CONDOR => 0.08,
            _ => 0.12,
        };
        m.vel += (veut - m.vel) * vif;
        let r = move_body(&self.srv.world, &mut m.pos, &mut m.vel, hw, h, 0.0, DT);
        if r.hit_wall {
            m.vel.y = m.vel.y.max(3.0);
            m.am.faune.but = None;
        }
        m.on_ground = false;
        if plat(m.vel).length() > 0.25 {
            m.yaw = m.vel.x.atan2(m.vel.z);
        }
    }

    /// Le colibri va de fleur en fleur, et boit sur place.
    fn colibri(&mut self, m: &mut Mob, sol: f64) -> Vec3 {
        if let Some((la, t)) = m.am.faune.but {
            m.am.faune.but = (t > 0).then_some((la, t - 1));
            let d = la - m.pos;
            if d.length() < 0.35 {
                // Il reste une seconde ou deux devant la fleur, tourne vers elle.
                m.am.faune.but = (t > 0).then_some((la, t.min(35) - 1));
                return d * 2.0;
            }
            return d.normalize_or_zero() * (d.length() * 3.0).min(8.0);
        }
        let o = cell(m.pos);
        for _ in 0..12 {
            let q = [o[0] + self.rng.range(-8, 9), (sol as i32) + self.rng.range(-3, 5), o[2] + self.rng.range(-8, 9)];
            if self.srv.world.get(q).is_some_and(|(b, _)| shared::flowers::bee_food(b)) {
                let a = self.rng.d() * std::f64::consts::TAU;
                m.am.faune.but = Some((Vec3::new(q[0] as f64 + 0.5 + a.sin() * 0.45, q[1] as f64 + 0.75, q[2] as f64 + 0.5 + a.cos() * 0.45), 140));
                return Vec3::ZERO;
            }
        }
        let a = self.rng.d() * std::f64::consts::TAU;
        if self.rng.range(0, 12) == 0 {
            m.am.faune.but = Some((Vec3::new(m.pos.x + a.sin() * 7.0, sol + 1.5 + self.rng.d() * 2.5, m.pos.z + a.cos() * 7.0), 60));
        }
        Vec3::new(0.0, (sol + 2.0 - m.pos.y).clamp(-1.5, 1.5), 0.0)
    }

    /// Les grands oiseaux tournent dans l'air chaud sans battre des ailes ; le pygargue plonge sur un poisson.
    fn plane(&mut self, m: &mut Mob, voisines: &Voisines, sol: f64, acts: &mut Vec<Act>) -> Vec3 {
        let (rayon, haut, vite) = if m.skin == CONDOR { (26.0, 34.0, 7.0) } else { (15.0, 20.0, 6.0) };
        // Le poisson qu'il a vu.
        if let Some(la) = self.chasse(m, voisines, acts) {
            m.am.faune.geste = 0;
            let d = la + Vec3::Y * 0.4 - m.pos;
            return d.normalize_or_zero() * 13.0;
        }
        let centre = match m.am.faune.but {
            Some((c, t)) if t > 0 && plat(c - m.pos).length() < 90.0 => {
                m.am.faune.but = Some((c, t - 1));
                c
            }
            // Il change de thermique toutes les deux minutes.
            _ => {
                let a = self.rng.d() * std::f64::consts::TAU;
                let c = m.pos + Vec3::new(a.sin(), 0.0, a.cos()) * rayon;
                m.am.faune.but = Some((c, 2400));
                c
            }
        };
        let d = plat(m.pos - centre);
        let tour = Vec3::new(d.z, 0.0, -d.x).normalize_or(Vec3::X);
        let rentre = -d.normalize_or_zero() * ((d.length() - rayon) * 0.3).clamp(-3.0, 4.0);
        let monte = (sol + haut - m.pos.y).clamp(-2.0, 3.0);
        // Il ne bat des ailes que pour prendre de la hauteur.
        m.am.faune.geste = if monte > 1.5 { 0 } else { geste::PLANE };
        (tour * vite + rentre).normalize_or_zero() * vite + Vec3::Y * monte
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::terre::USA;
    use std::sync::mpsc;

    type Boite = mpsc::Receiver<ServerMsg>;

    /// Une prairie de 81 blocs de cote en altitude, aux USA ; `bassin` : le sol y est creuse de tant de blocs d'eau.
    fn prairie(bassin: i32) -> (Server, Vec3) {
        let mut srv = Server::new(7, None);
        srv.dim = USA;
        srv.world.dim = USA;
        srv.spawning = false;
        for (dx, dz) in (-3..=3).flat_map(|a| (-3..=3).map(move |b| (a, b))) {
            srv.world.ensure((dx, dz));
        }
        for (x, z) in (-40..=40).flat_map(|a| (-40..=40).map(move |b| (a, b))) {
            srv.world.set([x, 300 - bassin, z], GRASS, 0);
            for y in 301 - bassin..=312 {
                srv.world.set([x, y, z], if y <= 300 { WATER } else { AIR }, 0);
            }
        }
        srv.world.updates.clear();
        srv.rules.difficulty = shared::rules::NORMAL;
        srv.time = 0.25;
        (srv, Vec3::new(0.5, 301.0, 0.5))
    }

    fn joueur(srv: &mut Server, pos: Vec3, tient: Option<items::Id>) -> Boite {
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, pos.to_array());
        (c.ready, c.dim, c.sel) = (true, srv.dim, 0);
        c.inv[0] = tient.map(|id| Stack::new(id, 16));
        srv.clients.insert(1, c);
        rx
    }

    fn nait(srv: &mut Server, e: shared::mobs::Espece, pos: Vec3) -> u32 {
        srv.spawn_mob(e, pos, 0.0, mk::max_hp(e));
        srv.mobs.last().unwrap().id
    }

    fn mob(srv: &mut Server, id: u32) -> &mut Mob {
        srv.mobs.iter_mut().find(|m| m.id == id).unwrap()
    }

    fn avance(srv: &mut Server, n: u32) {
        for _ in 0..n {
            srv.tick += 1;
            srv.tick_mobs();
        }
    }

    /// Le geste le plus vu en `n` ticks, zero compris seulement si elle n'a rien fait.
    fn gestes(srv: &mut Server, id: u32, n: u32) -> Vec<i16> {
        let mut vus = Vec::new();
        for _ in 0..n {
            avance(srv, 1);
            let g = mob(srv, id).am.faune.geste;
            if g != 0 && !vus.contains(&g) {
                vus.push(g);
            }
        }
        vus
    }

    /// V10 : l'antilope et le cerf fuient qui approche, pas qui leur tend a manger.
    #[test]
    fn elles_fuient_qui_approche() {
        for e in [ANTILOPE, CERF_DE_VIRGINIE, WAPITI, COYOTE, DINDON_SAUVAGE, GEOCOUCOU] {
            let (mut srv, c) = prairie(0);
            let _rx = joueur(&mut srv, c, None);
            let id = nait(&mut srv, e, c + Vec3::X * 4.0);
            avance(&mut srv, 60);
            let d = mob(&mut srv, id).pos.distance(c);
            assert!(d > 7.0, "{} : {d}", mk::label(e));
            let (mut srv, c) = prairie(0);
            let _rx = joueur(&mut srv, c, Some(betes_mange(e)));
            let id = nait(&mut srv, e, c + Vec3::X * 4.0);
            avance(&mut srv, 60);
            let d = mob(&mut srv, id).pos.distance(c);
            assert!(d < 7.0, "{} ne vient pas : {d}", mk::label(e));
        }
    }

    fn betes_mange(e: shared::mobs::Espece) -> items::Id {
        shared::betes::fiche(e).unwrap().mange[0]
    }

    /// V10, V11 : chacune a son geste quand on l'approche.
    #[test]
    fn chacune_a_son_geste() {
        for (e, g, d) in [(OPOSSUM, geste::COUCHE, 2.5), (MOUFETTE, geste::QUEUE, 3.0), (CROTALE, geste::QUEUE, 4.0), (CHIEN_DE_PRAIRIE, geste::DRESSE, 9.0), (TORTUE_DU_DESERT, geste::RENTRE, 2.0)] {
            let (mut srv, c) = prairie(0);
            let _rx = joueur(&mut srv, c, None);
            let id = nait(&mut srv, e, c + Vec3::X * d);
            let vus = gestes(&mut srv, id, 30);
            assert!(vus.contains(&g), "{} : {vus:?}", mk::label(e));
        }
        // Le tatou saute.
        let (mut srv, c) = prairie(0);
        let _rx = joueur(&mut srv, c, None);
        let id = nait(&mut srv, TATOU, c + Vec3::X * 2.5);
        let mut haut: f64 = 0.0;
        for _ in 0..40 {
            avance(&mut srv, 1);
            haut = haut.max(mob(&mut srv, id).pos.y - c.y);
        }
        assert!(haut > 0.8, "{haut}");
    }

    /// La moufette previent, puis asperge qui reste : la nausee.
    #[test]
    fn la_moufette_asperge_qui_insiste() {
        let (mut srv, c) = prairie(0);
        let _rx = joueur(&mut srv, c, None);
        nait(&mut srv, MOUFETTE, c + Vec3::X * 3.0);
        avance(&mut srv, 20);
        assert!(!srv.clients[&1].effects.has(shared::effects::NAUSEA), "elle previent d'abord");
        avance(&mut srv, 60);
        assert!(srv.clients[&1].effects.has(shared::effects::NAUSEA));
    }

    /// Le crotale sonne, et ne mord que qui reste contre lui.
    #[test]
    fn le_crotale_previent_avant_de_mordre() {
        for (d, mord) in [(4.0, false), (1.0, true)] {
            let (mut srv, c) = prairie(0);
            let rx = joueur(&mut srv, c, None);
            nait(&mut srv, CROTALE, c + Vec3::X * d);
            avance(&mut srv, 25);
            let sonne = rx.try_iter().any(|m| matches!(m, ServerMsg::Sound { kind: shared::proto::sound::BETE, pitch: shared::proto::sound::BETE_SONNETTE, .. }));
            assert!(sonne && !srv.clients[&1].effects.has(shared::effects::POISON), "a {d} blocs");
            avance(&mut srv, 60);
            assert_eq!(srv.clients[&1].effects.has(shared::effects::POISON), mord, "a {d} blocs");
        }
    }

    /// L'orignal et le grizzly chargent de pres ; en paisible, jamais.
    #[test]
    fn celles_qu_il_ne_faut_pas_approcher() {
        for e in [ORIGNAL, GRIZZLY] {
            for paix in [false, true] {
                let (mut srv, c) = prairie(0);
                if paix {
                    srv.rules.difficulty = shared::rules::PEACEFUL;
                }
                let _rx = joueur(&mut srv, c, None);
                nait(&mut srv, e, c + Vec3::X * 4.0);
                let avant = srv.clients[&1].hp;
                for _ in 0..80 {
                    avance(&mut srv, 1);
                }
                assert_eq!(srv.clients[&1].hp < avant, !paix, "{} paix {paix}", mk::label(e));
            }
        }
    }

    /// Le puma n'attaque que la nuit, et pas de face.
    #[test]
    fn le_puma_n_ose_pas_de_face() {
        for (heure, face, touche) in [(0.25, false, false), (0.75, true, false), (0.75, false, true)] {
            let (mut srv, c) = prairie(0);
            srv.time = heure;
            let _rx = joueur(&mut srv, c, None);
            // Il arrive par l'est ; on le regarde, ou on lui tourne le dos.
            srv.clients.get_mut(&1).unwrap().yaw = if face { std::f64::consts::FRAC_PI_2 } else { -std::f64::consts::FRAC_PI_2 };
            nait(&mut srv, PUMA, c + Vec3::X * 9.0);
            let avant = srv.clients[&1].hp;
            avance(&mut srv, 110);
            assert_eq!(srv.clients[&1].hp < avant, touche, "heure {heure} face {face}");
        }
    }

    /// Le raton prend de quoi manger dans un coffre decouvert, et le rend avec sa peau ; un bloc dessus l'en empeche.
    #[test]
    fn le_raton_ouvre_les_coffres_mal_fermes() {
        for couvert in [false, true] {
            let (mut srv, c) = prairie(0);
            srv.time = 0.75;
            let t = [4, 301, 0];
            srv.world.set(t, CHEST, 0);
            let mut slots = srv.world.chests.remove(&t).unwrap_or_default();
            if slots.is_empty() {
                slots.resize(27, None);
            }
            slots[3] = Some(Stack::new(items::APPLE, 5));
            srv.world.chests.insert(t, slots);
            if couvert {
                srv.world.set([4, 302, 0], STONE, 0);
            }
            let id = nait(&mut srv, RATON, c);
            avance(&mut srv, 400);
            let reste = srv.world.chests[&t][3].map_or(0, |s| s.n);
            assert_eq!(reste, if couvert { 5 } else { 4 });
            assert_eq!(mob(&mut srv, id).am.faune.vol.is_some(), !couvert);
        }
    }

    /// Le castor barre un ruisseau ; avec la regle `mobGriefing` a faux, il ne touche a rien.
    #[test]
    fn le_castor_barre_le_ruisseau() {
        for permis in [true, false] {
            let (mut srv, _) = prairie(0);
            for (x, z) in (-2..=2).flat_map(|x| (-30..=30).map(move |z| (x, z))) {
                srv.world.set([x, 299, z], GRASS, 0);
                srv.world.set([x, 300, z], WATER, 0);
            }
            srv.world.updates.clear();
            srv.game.set(shared::gamerules::MOB_GRIEFING, if permis { "vrai" } else { "faux" }).unwrap();
            nait(&mut srv, CASTOR, Vec3::new(0.5, 300.2, 0.5));
            avance(&mut srv, 3000);
            let n = (-40..=40).flat_map(|x| (-40..=40).map(move |z| [x, 300, z])).filter(|p| srv.world.get(*p).is_some_and(|b| b.0 == BARRAGE)).count();
            assert_eq!(n, if permis { 5 } else { 0 });
        }
    }

    /// V12 : elles restent dans l'eau ou pres d'elle ; la loutre se met sur le dos, la baleine souffle.
    #[test]
    fn celles_de_l_eau_nagent() {
        for e in [CASTOR, ALLIGATOR, TORTUE_HAPPEUSE, HOMARD, CRABE_BLEU, LOUTRE, OTARIE, LAMANTIN, BALEINE, SILURE, PERCHE_NOIRE, SAUMON_DES_LACS] {
            let (mut srv, _) = prairie(10);
            let id = nait(&mut srv, e, Vec3::new(0.5, 295.0, 0.5));
            let mut loin: f64 = 0.0;
            for _ in 0..600 {
                avance(&mut srv, 1);
                let p = mob(&mut srv, id).pos;
                loin = loin.max(p.distance(Vec3::new(0.5, 295.0, 0.5)));
            }
            let m = mob(&mut srv, id);
            assert!(m.hp == m.max_hp() && loin > 0.8 && m.pos.y < 303.0, "{} : {} PV, a {loin}, en {}", mk::label(e), m.hp, m.pos);
        }
        for (e, g) in [(LOUTRE, geste::DOS), (BALEINE, geste::SOUFFLE)] {
            let (mut srv, _) = prairie(10);
            let id = nait(&mut srv, e, Vec3::new(0.5, 296.0, 0.5));
            let vus = gestes(&mut srv, id, 2500);
            assert!(vus.contains(&g), "{} : {vus:?}", mk::label(e));
        }
    }

    /// Celles qui volent restent en l'air, et l'aube eteint les lucioles.
    #[test]
    fn celles_de_l_air_volent() {
        for e in [PYGARGUE, CONDOR, COLIBRI, MONARQUE] {
            let (mut srv, c) = prairie(0);
            let id = nait(&mut srv, e, c + Vec3::Y * 6.0);
            let mut bas = f64::MAX;
            for _ in 0..400 {
                avance(&mut srv, 1);
                bas = bas.min(mob(&mut srv, id).pos.y - 301.0);
            }
            assert!(bas > 0.3, "{} : {bas}", mk::label(e));
        }
        let (mut srv, c) = prairie(0);
        srv.time = 0.75;
        let id = nait(&mut srv, LUCIOLE, c + Vec3::Y);
        avance(&mut srv, 300);
        assert!(!mob(&mut srv, id).dead);
        srv.time = 0.25;
        avance(&mut srv, 1200);
        assert!(srv.mobs.iter().all(|m| m.id != id || m.dead));
    }

    /// V11 : le puma chasse le cerf, une seule fois ; le pygargue pique sur un poisson.
    #[test]
    fn les_chasseurs_chassent() {
        for (chasseur, proie, bassin, haut) in [(PUMA, CERF_DE_VIRGINIE, 0, 0.0), (COYOTE, CHIEN_DE_PRAIRIE, 0, 0.0), (PYGARGUE, SILURE, 3, 8.0)] {
            let (mut srv, c) = prairie(bassin);
            nait(&mut srv, chasseur, c + Vec3::Y * haut);
            let id = nait(&mut srv, proie, c + Vec3::new(5.0, if bassin > 0 { -1.5 } else { 0.0 }, 0.0));
            let mut touchee = false;
            for _ in 0..900 {
                avance(&mut srv, 1);
                touchee |= srv.mobs.iter().find(|m| m.id == id).is_none_or(|m| m.hp < m.max_hp());
            }
            assert!(touchee, "{} laisse {}", mk::label(chasseur), mk::label(proie));
        }
    }

    /// V14 : hors de son climat, elle mange mais ne fait pas de petits.
    #[test]
    fn l_orignal_s_ennuie_au_desert() {
        for (contree, aime) in [(shared::usa::contrees::BOIS_DU_NORD, true), (shared::usa::contrees::SONORA, false)] {
            let (mut srv, [x, y, z]) = crate::champs::essai::champ(USA, contree);
            srv.rules.difficulty = shared::rules::PEACEFUL;
            srv.spawning = false;
            let c = Vec3::new(x as f64 + 0.5, y as f64, z as f64 + 0.5);
            let _rx = joueur(&mut srv, c, Some(betes_mange(ORIGNAL)));
            let id = nait(&mut srv, ORIGNAL, c + Vec3::X * 2.0);
            srv.interact(1, id);
            assert_eq!(mob(&mut srv, id).love > 0.0, aime, "{}", contree.name());
            assert!(mob(&mut srv, id).pet.kept && srv.clients[&1].inv[0].unwrap().n == 15);
        }
    }

    /// Chaque contree a ses betes sauvages, qui s'y plaisent, et chaque bete sauvage nait quelque part.
    #[test]
    fn chaque_bete_nait_quelque_part() {
        let (mut vues, mut tristes) = (std::collections::HashSet::new(), Vec::new());
        for p in (0..shared::usa::contrees::CONTREES.len() as u32).map(|k| shared::gen::Pays::Autre(shared::registre::PAYS + k)) {
            let sol = amerique::betes_de(p);
            assert!(p.is_ocean() || !sol.is_empty(), "{} est vide", p.name());
            let (n, f) = amerique::eaux_de(p);
            let ciel = [true, false].map(|j| amerique::volantes_de(p, j)).concat();
            let nuit = amerique::monstres_de(p);
            for e in sol.iter().chain(&nuit).chain(&n).chain(&f).map(|x| x.0).chain(ciel.iter().map(|x| x.0)) {
                vues.insert(e);
                if carac::sauvage(e) && !carac::legende(e) && carac::s_y_plait(e, p).is_err() {
                    tristes.push(format!("{} en {} ({} {})", mk::label(e), p.name(), p.temperature(), p.downfall()));
                }
            }
        }
        assert!(tristes.is_empty(), "elles s'ennuient la ou elles naissent :\n{}", tristes.join("\n"));
        // Les betes des autres pays naissent chez elles (voir leurs essais).
        for e in shared::betes::de(shared::terre::USA).filter(|e| carac::propre(*e)) {
            // Les rares paraissent d'eux-memes (voir `legendes`), les boss se meritent, les pirates gardent leur galion.
            if (CAVALIER..=PIRATE).contains(&e) {
                continue;
            }
            assert!(vues.contains(&e), "{} ne nait nulle part", mk::label(e));
        }
    }
}
