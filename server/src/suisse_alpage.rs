//! L'etape 3 de la Suisse cote serveur (lots B2, B3 et B5 de son plan) ; ce qui ne change pas est dans
//! `shared::suisse::{vergers, bisse, foin, alpage}` :
//! - le bisse arrose les champs a quatre blocs de lui, s'il est en eau ; dans les Grandes vallees, une culture sur une
//!   terre seche attend l'eau ; la vigne contre un mur de pierres seches, face au sud, pousse deux fois plus vite ;
//! - les herbes cassees en Suisse cachent les graines de leur contree ;
//! - la faux couche un pre en andains, qui sechent un jour sans pluie ; une bete de ferme sous la neige ne donne du
//!   lait que si elle a du foin a l'etable (une botte a six blocs) ou si on lui en a donne a la main ce jour-la ;
//! - les troupeaux : les betes de ferme proches font un troupeau, mene par sa reine. Les vaches d'Herens luttent pour
//!   l'etre, front contre front, sans se blesser ; la vaincue s'en va. La poya les monte a l'alpage, la desalpe les
//!   redescend, fleuris, cloches au cou. Un joueur qui mene la reine (en laisse, ou au cor des Alpes) mene tout le
//!   troupeau. La sonnaille s'accroche au cou d'une bete.
use super::*;
use crate::meteo::Precip;
use shared::apport as ap;
use shared::blocks::*;
use shared::suisse::alpage::{self as al, Saison};
use shared::suisse::{bisse, foin, vergers};
use std::collections::{HashMap, HashSet};

/// Deux betes a moins de dix blocs l'une de l'autre sont du meme troupeau.
const LIEN: f64 = 10.0;
/// En route, la reine attend celles qui sont a plus de quatorze blocs d'elle.
const ATTENDRE: f64 = 14.0;
/// Arrivee : la reine a quatre blocs du but, toutes a douze blocs d'elle.
const ARRIVE: f64 = 4.0;
const RASSEMBLE: f64 = 12.0;
/// Une bete suit sa reine a trois blocs.
const SUIT: f64 = 3.0;
/// La vaincue s'en va, quatre secondes, a dix blocs de la reine.
const FUITE: u64 = 80;
const AU_LOIN: f64 = 10.0;
/// Le cor des Alpes : le troupeau suit le joueur une minute.
const GUIDE: u64 = 1200;
/// La reine du troupeau entend le cor a cette distance.
const COR: f64 = 64.0;

/// Les troupeaux de Suisse, et les betes nourries de foin a la main (jusqu'a quel tick).
#[derive(Default)]
pub(crate) struct Alpage {
    pub(crate) troupeaux: Vec<Troupeau>,
    nourries: HashMap<u32, u64>,
}

/// Un troupeau : sa reine, ses betes, ou il va.
#[derive(Clone, Debug, Default)]
pub(crate) struct Troupeau {
    pub(crate) reine: u32,
    pub(crate) membres: Vec<u32>,
    /// Les vaches d'Herens qui ont deja lutte cette saison, et la lutte en cours (la rivale, depuis combien de ticks).
    defiees: Vec<u32>,
    pub(crate) lutte: Option<(u32, u32)>,
    /// La route en cours (la poya ou la desalpe) et son but ; d'ou il est parti a la poya.
    pub(crate) route: Option<(Saison, Vec3)>,
    maison: Option<Vec3>,
    /// La-haut, a l'alpage.
    pub(crate) en_haut: bool,
    /// Les cycles dont la poya, puis la desalpe, sont faites.
    poya_faite: Option<u64>,
    desalpe_faite: Option<u64>,
    /// Le joueur qui l'a appele au cor, jusqu'a quel tick.
    guide: Option<(u32, u64)>,
    /// Fleuri, a la desalpe.
    pub(crate) fleuri: bool,
    /// Les vaincues qui s'en vont : ou, jusqu'a quel tick.
    fuites: Vec<(u32, Vec3, u64)>,
}

fn case(p: Vec3) -> [i32; 3] {
    [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32]
}

fn plat(a: Vec3, b: Vec3) -> f64 {
    Vec3::new(a.x - b.x, 0.0, a.z - b.z).length()
}

impl Server {
    /// Le servan content a soigne l'etable : les betes d'alentour sont nourries pour un jour (voir `suisse_legendes`).
    pub(crate) fn nourrir_autour(&mut self, p: Vec3, r: f64) {
        let jusqu = self.tick + foin::JOUR;
        let ids: Vec<u32> = self.mobs.iter().filter(|m| shared::suisse::betes::de_la_ferme(m.skin) && m.pos.distance(p) < r).map(|m| m.id).collect();
        self.alpage.nourries.extend(ids.into_iter().map(|id| (id, jusqu)));
    }

    // ------------------------------------------------------------ les champs (B2)

    /// Un bisse en eau arrose-t-il la terre labouree en `p` ?
    pub(crate) fn bisse_arrose(&self, p: [i32; 3]) -> bool {
        bisse::arrose(p, &|q| self.block_at(q).0)
    }

    /// Ce que l'eau change a la pousse en `p` : rien, sauf dans les Grandes vallees, ou une culture sur une terre
    /// labouree seche attend l'eau.
    pub(crate) fn eau_des_vallees(&self, p: [i32; 3]) -> f64 {
        if self.dim != shared::terre::SUISSE || !bisse::seche(shared::gen::pays_at(self.world.graine(), p[0], p[2])) {
            return 1.0;
        }
        match self.block_at([p[0], p[1] - 1, p[2]]) {
            (FARMLAND, 0) => 0.0,
            _ => 1.0,
        }
    }

    /// La vigne contre un mur de pierres seches, face au sud : deux fois plus vite.
    pub(crate) fn mur_de_vigne(&self, p: [i32; 3], b: B) -> f64 {
        let n = vergers::NORD;
        if vergers::mur_de_vigne(b, self.block_at([p[0] + n[0], p[1] + n[1], p[2] + n[2]]).0) { vergers::MUR } else { 1.0 }
    }

    /// Une touffe d'herbe cassee en Suisse : peut-etre une graine de sa contree.
    pub(crate) fn herbe_suisse(&mut self, p: [i32; 3], b: B) -> Option<Stack> {
        if self.dim != shared::terre::SUISSE || b != TALLGRASS || self.dig_tool == Some(items::SHEARS) {
            return None;
        }
        let pays = shared::gen::pays_at(self.world.graine(), p[0], p[2]);
        vergers::herbe(pays, &mut self.rng)
    }

    // ------------------------------------------------------------ le foin (B3)

    /// La faux sur un pre : l'herbe d'un carre de trois sur trois tombe en andains.
    pub(crate) fn faucher(&mut self, id: u32, p: [i32; 3]) -> bool {
        let sol = match self.block_at(p).0 {
            GRASS => p,
            b if foin::fauchable(b) && self.block_at([p[0], p[1] - 1, p[2]]).0 == GRASS => [p[0], p[1] - 1, p[2]],
            _ => return false,
        };
        let sens = self.clients.get(&id).map_or(0, |c| (((c.yaw / std::f64::consts::FRAC_PI_2).round() as i32).rem_euclid(4)) as u8);
        let mut n = 0;
        for dz in -1..=1 {
            for dx in -1..=1 {
                let q = [sol[0] + dx, sol[1], sol[2] + dz];
                let haut = [q[0], q[1] + 1, q[2]];
                let (hb, _) = self.block_at(haut);
                if self.block_at(q).0 != GRASS || !(hb == AIR || foin::fauchable(hb)) {
                    continue;
                }
                // L'herbe haute de deux blocs tombe tout entiere.
                let dessus = [q[0], q[1] + 2, q[2]];
                if hb != AIR && self.block_at(dessus).0 == hb {
                    self.world.set(dessus, AIR, 0);
                }
                self.world.set(haut, ap::ANDAIN, foin::meta(sens, 0));
                n += 1;
            }
        }
        if n == 0 {
            return false;
        }
        self.wear_held(id);
        self.sound(p, shared::proto::sound::BLOC, shared::proto::sound::BLOC_CUEILLETTE);
        true
    }

    /// Un andain au tick au hasard : il seche, ou la pluie le mouille.
    pub(crate) fn foin_tick(&mut self, p: [i32; 3], b: B, m: u8) {
        let mouille = self.precip_at([p[0], p[1] + 1, p[2]]) != Precip::None;
        // La pluie mouille tout de suite ; le soleil met ses jours.
        let n = if mouille { 1 } else { self.crans(shared::temps::FOIN / foin::SECHAGE as f64, foin::SECHAGE as u32) };
        let mut ici = (b, m);
        for _ in 0..n {
            match foin::seche(ici.0, ici.1, mouille) {
                Some(x) => ici = x,
                None => break,
            }
        }
        if ici != (b, m) {
            self.world.set(p, ici.0, ici.1);
        }
    }

    /// Une bete sous la neige : de la neige sous ses pieds ou sur elle, ou qui tombe sur elle.
    pub(crate) fn sous_la_neige(&self, pos: Vec3) -> bool {
        let c = case(pos);
        let sous = self.block_at([c[0], c[1] - 1, c[2]]).0;
        self.block_at(c).0 == SNOW_LAYER || matches!(sous, SNOW | SNOW_LAYER) || self.precip_at([c[0], c[1] + 1, c[2]]) == Precip::Snow
    }

    /// Cette bete a-t-elle du foin : une botte a l'etable, ou donne a la main ce jour-la ?
    pub(crate) fn a_du_foin(&self, mob: u32, pos: Vec3) -> bool {
        if self.alpage.nourries.get(&mob).is_some_and(|t| *t > self.tick) {
            return true;
        }
        let c = case(pos);
        let r = foin::ETABLE;
        (-2..=3).any(|dy| (-r..=r).any(|dz| (-r..=r).any(|dx| foin::nourrit(self.block_at([c[0] + dx, c[1] + dy, c[2] + dz]).0))))
    }

    /// Le clic droit sur une bete de ferme de Suisse : la sonnaille, le foin, le seau sous la neige. Vrai s'il a servi.
    pub(crate) fn alpage_interact(&mut self, id: u32, mob_id: u32) -> bool {
        let Some(i) = self.mobs.iter().position(|m| m.id == mob_id && m.hp > 0.0 && !m.dead && m.age >= 0.0 && al::du_troupeau(m.skin)) else { return false };
        let Some(c) = self.clients.get(&id).filter(|c| !c.dead && c.eye().distance(self.mobs[i].pos) <= 6.0) else { return false };
        let (pos, skin) = (self.mobs[i].pos, self.mobs[i].skin);
        match c.held() {
            Some(ap::SONNAILLE) if self.mobs[i].head.is_none() => {
                self.mobs[i].head = Some(Stack::new(ap::SONNAILLE, 1));
                self.consume_held(id);
                self.sound(case(pos), shared::proto::sound::BONSHO, 0);
                true
            }
            Some(ap::FOIN) => {
                self.alpage.nourries.insert(mob_id, self.tick + foin::JOUR);
                self.consume_held(id);
                self.broadcast(ServerMsg::Particles { kind: 17, pos: [pos.x, pos.y + 1.0, pos.z], delta: [0.4, 0.3, 0.4], speed: 0.0, count: 5 }, None);
                true
            }
            Some(items::BUCKET) if !self.vrai_vivant() && shared::ferme::traite(skin) && self.sous_la_neige(pos) && !self.a_du_foin(mob_id, pos) => {
                self.tell(id, "Sous la neige, elle n'a rien à brouter : mettez du foin à l'étable, ou donnez-lui-en", shared::proto::chat::INFO);
                true
            }
            _ => false,
        }
    }

    /// G4 : un alpage n'est habite que quand le troupeau y est. Le reste de l'annee ses gens sont en bas, sauf celui qui
    /// connait deja un joueur : il garde la cabane. Vrai s'il est desert : il ne s'y vote rien, il ne s'y fete rien.
    pub(crate) fn alpage_desert(&mut self, v: &shared::villages::Village) -> bool {
        if v.sorte.mot() != "alpage" {
            return false;
        }
        let cle = crate::commune::cle(self.dim, v);
        let place = Vec3::new(v.site[0] as f64 + 0.5, v.site[1] as f64 + 1.0, v.site[2] as f64 + 0.5);
        if al::saison(self.jour_ici()) != Saison::Plaine {
            if let Some(n) = self.vie.estives.remove(&cle) {
                for k in 0..n as i32 {
                    let p = self.se_tenir(place + Vec3::new((k % 4 * 2 - 3) as f64, 0.0, (k / 4 * 2 - 2) as f64));
                    self.spawn_mob(shared::suisse::betes::HABITANT, p, 0.0, shared::mobs::max_hp(shared::mobs::VILLAGER));
                }
                self.dire_au_bourg(place, &shared::usa::dits::dit("L'alpage se réveille : ses gens sont montés avec le troupeau.", &[]));
            }
            return false;
        }
        let partent: Vec<u32> = self.mobs.iter().filter(|m| m.kind == shared::mobs::VILLAGER && m.name.is_none() && m.tags.is_empty() && m.folk.xp == 0 && m.folk.level <= 1 && m.pos.distance(place) < 48.0).map(|m| m.id).collect();
        if !partent.is_empty() {
            let n = self.vie.estives.entry(cle).or_default();
            *n = n.saturating_add(partent.len() as u8).min(12);
            self.mobs.retain(|m| !partent.contains(&m.id));
            for id in partent {
                self.broadcast(ServerMsg::MobRemove { id }, None);
            }
            self.dire_au_bourg(place, &shared::usa::dits::dit("Les cabanes sont fermées : les gens de l'alpage sont en bas, avec le troupeau. Ils remonteront à la poya.", &[]));
        }
        true
    }

    // ------------------------------------------------------------ l'alpage (B5)

    /// Un tick des troupeaux, apres les laisses et avant les creatures : il donne a chaque bete le but de sa marche.
    pub(crate) fn tick_alpage(&mut self) {
        if self.dim != shared::terre::SUISSE {
            return;
        }
        if self.tick % 40 == 0 || self.alpage.troupeaux.is_empty() && self.tick % 10 == 0 {
            self.former_troupeaux();
        }
        let mut tous = std::mem::take(&mut self.alpage.troupeaux);
        for t in tous.iter_mut() {
            self.conduire(t);
        }
        tous.retain(|t| !t.membres.is_empty());
        self.alpage.troupeaux = tous;
    }

    fn vivante(&self, id: u32) -> Option<usize> {
        self.mobs.iter().position(|m| m.id == id && m.hp > 0.0 && !m.dead)
    }

    /// Rassemble en troupeaux les betes de ferme proches ; ceux qui sont en route gardent leurs betes.
    pub(crate) fn former_troupeaux(&mut self) {
        let jour = self.day;
        let anciens = std::mem::take(&mut self.alpage.troupeaux);
        let mut prises: HashSet<u32> = HashSet::new();
        let mut neufs: Vec<Troupeau> = Vec::new();
        for mut t in anciens.iter().cloned() {
            if t.route.is_none() && t.guide.is_none() {
                continue;
            }
            t.membres.retain(|id| self.vivante(*id).is_some());
            if t.membres.is_empty() {
                continue;
            }
            if !t.membres.contains(&t.reine) {
                let betes: Vec<(u32, u32)> = t.membres.iter().filter_map(|id| self.vivante(*id).map(|i| (*id, self.mobs[i].skin))).collect();
                t.reine = al::meneuse(&betes, jour).unwrap_or(t.membres[0]);
            }
            prises.extend(t.membres.iter().copied());
            neufs.push(t);
        }
        let libres: Vec<(u32, u32, Vec3)> = self.mobs.iter().filter(|m| m.hp > 0.0 && !m.dead && m.age >= 0.0 && al::du_troupeau(m.skin) && !prises.contains(&m.id) && !m.tags.iter().any(|t| t == crate::fetes_alpes::CORTEGE)).map(|m| (m.id, m.skin, m.pos)).collect();
        // Les groupes : deux betes a moins de LIEN l'une de l'autre sont ensemble.
        let mut chef: Vec<usize> = (0..libres.len()).collect();
        fn racine(chef: &mut [usize], k: usize) -> usize {
            let mut r = k;
            while chef[r] != r {
                chef[r] = chef[chef[r]];
                r = chef[r];
            }
            r
        }
        for a in 0..libres.len() {
            for b in a + 1..libres.len() {
                if libres[a].2.distance(libres[b].2) <= LIEN {
                    let (ra, rb) = (racine(&mut chef, a), racine(&mut chef, b));
                    chef[ra.max(rb)] = ra.min(rb);
                }
            }
        }
        let mut groupes: HashMap<usize, Vec<(u32, u32)>> = HashMap::new();
        for k in 0..libres.len() {
            let r = racine(&mut chef, k);
            groupes.entry(r).or_default().push((libres[k].0, libres[k].1));
        }
        let mut groupes: Vec<Vec<(u32, u32)>> = groupes.into_values().filter(|g| g.len() >= 2).collect();
        groupes.sort_by_key(|g| g.iter().map(|b| b.0).min());
        for g in groupes {
            let ids: Vec<u32> = g.iter().map(|b| b.0).collect();
            // Le troupeau d'avant, s'il retrouve sa reine.
            let mut t = anciens.iter().find(|t| t.route.is_none() && t.guide.is_none() && ids.contains(&t.reine)).cloned().unwrap_or_else(|| Troupeau { reine: al::meneuse(&g, jour).unwrap_or(ids[0]), ..Default::default() });
            t.membres = ids;
            if t.lutte.is_some_and(|(r, _)| !t.membres.contains(&r)) {
                t.lutte = None;
            }
            neufs.push(t);
        }
        self.alpage.troupeaux = neufs;
    }

    /// Met un troupeau en route vers `but` : la poya ou la desalpe (les essais, et ce qui le menera un jour a la main).
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn mener(&mut self, k: usize, s: Saison, but: Vec3) {
        let Some(mut t) = self.alpage.troupeaux.get_mut(k).map(std::mem::take) else { return };
        let centre = t.membres.iter().filter_map(|id| self.mobs.iter().find(|m| m.id == *id)).fold(Vec3::ZERO, |a, m| a + m.pos) / t.membres.len().max(1) as f64;
        self.partir(&mut t, s, but, centre);
        self.alpage.troupeaux[k] = t;
    }

    /// Le cor des Alpes : la reine qui l'entend vient au joueur, et tout son troupeau avec elle.
    pub(crate) fn cor_appelle_le_troupeau(&mut self, id: u32, ici: Vec3) {
        let fin = self.tick + GUIDE;
        for t in self.alpage.troupeaux.iter_mut() {
            if self.mobs.iter().any(|m| m.id == t.reine && m.pos.distance(ici) <= COR) {
                t.guide = Some((id, fin));
            }
        }
    }

    /// Donne a chaque bete d'un troupeau le but de ce tick.
    fn conduire(&mut self, t: &mut Troupeau) {
        t.membres.retain(|id| self.vivante(*id).is_some());
        if t.membres.is_empty() {
            return;
        }
        let jour = self.day;
        if !t.membres.contains(&t.reine) {
            let betes: Vec<(u32, u32)> = t.membres.iter().filter_map(|id| self.vivante(*id).map(|i| (*id, self.mobs[i].skin))).collect();
            t.reine = al::meneuse(&betes, jour).unwrap_or(t.membres[0]);
            t.lutte = None;
        }
        let Some(ri) = self.vivante(t.reine) else { return };
        let rp = self.mobs[ri].pos;
        // Le cor : le joueur parti ou le temps passe, le troupeau ne le suit plus.
        if let Some((g, fin)) = t.guide {
            if self.tick > fin || !self.clients.get(&g).is_some_and(|c| c.ready && !c.dead && c.dim == self.dim && Vec3::from(c.pos).distance(rp) <= COR * 2.0) {
                t.guide = None;
            }
        }
        // La saison : la poya, la desalpe.
        let (s, c) = (al::saison(jour), al::cycle(jour));
        if t.route.is_none() && t.guide.is_none() {
            let seed = self.world.graine();
            match s {
                Saison::Poya if !t.en_haut && t.poya_faite != Some(c) => {
                    t.poya_faite = Some(c);
                    if let Some(p) = al::chercher(seed, rp.x as i32, rp.z as i32, true) {
                        self.partir(t, Saison::Poya, Vec3::new(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5), rp);
                    }
                }
                Saison::Desalpe if t.en_haut && t.desalpe_faite != Some(c) => {
                    t.desalpe_faite = Some(c);
                    let but = t.maison.or_else(|| al::chercher(seed, rp.x as i32, rp.z as i32, false).map(|p| Vec3::new(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5)));
                    if let Some(but) = but {
                        self.partir(t, Saison::Desalpe, but, rp);
                    }
                }
                _ => {}
            }
        }
        let pos = |srv: &Server, id: u32| srv.vivante(id).map(|i| srv.mobs[i].pos);
        // Le but de la reine, et si les autres la suivent.
        let mut but_reine: Option<Vec3> = None;
        let mut suivre = false;
        if let Some((g, _)) = t.guide {
            but_reine = self.clients.get(&g).map(|c| Vec3::from(c.pos));
            suivre = true;
        } else if self.mobs[ri].leash.to.is_some() {
            // Un joueur la mene : tout le troupeau vient.
            suivre = true;
        } else if let Some((sa, but)) = t.route {
            suivre = true;
            let loin = t.membres.iter().any(|id| pos(self, *id).is_some_and(|p| p.distance(rp) > ATTENDRE));
            but_reine = Some(if loin { rp } else { but });
            if plat(rp, but) <= ARRIVE && t.membres.iter().all(|id| pos(self, *id).is_some_and(|p| p.distance(rp) <= RASSEMBLE)) {
                t.route = None;
                t.en_haut = sa == Saison::Poya;
                // A l'alpage, les reines luttent de nouveau ; en bas, les fleurs tombent.
                if sa == Saison::Poya {
                    t.defiees.clear();
                } else {
                    t.fleuri = false;
                }
            }
        } else {
            self.lutte_des_reines(t);
        }
        // La lutte en cours : les deux s'avancent l'une vers l'autre, et poussent front contre front.
        if let Some((riv, _)) = t.lutte {
            if let (Some(a), Some(b)) = (pos(self, t.reine), pos(self, riv)) {
                self.vers(t.reine, b, 0.8);
                self.vers(riv, a, 0.8);
            }
        }
        if let Some(b) = but_reine {
            self.vers(t.reine, b, 1.0);
        }
        let tick = self.tick;
        t.fuites.retain(|f| f.2 > tick);
        for id in t.membres.clone() {
            if id == t.reine || t.lutte.is_some_and(|(r, _)| r == id) {
                continue;
            }
            if let Some(f) = t.fuites.iter().find(|f| f.0 == id) {
                self.vers(id, f.1, 1.0);
            } else if suivre && pos(self, id).is_some_and(|p| p.distance(rp) > SUIT) {
                self.vers(id, rp, 1.15);
            }
        }
        // Les cloches de la route, les fleurs de la desalpe, les sonnailles.
        if suivre && tick % 60 == u64::from(t.reine % 60) {
            self.sound(case(rp), shared::proto::sound::BONSHO, 0);
        }
        if t.fleuri && tick % 20 == 0 {
            for id in &t.membres {
                if let Some(p) = pos(self, *id) {
                    self.broadcast(ServerMsg::Particles { kind: 13, pos: [p.x, p.y + 1.1, p.z], delta: [0.3, 0.2, 0.3], speed: 0.01, count: 2 }, None);
                }
            }
        }
    }

    fn partir(&mut self, t: &mut Troupeau, s: Saison, but: Vec3, rp: Vec3) {
        if s == Saison::Poya {
            t.maison = Some(rp);
        }
        t.route = Some((s, but));
        t.lutte = None;
        t.fleuri = s == Saison::Desalpe;
        let dit = if s == Saison::Poya { "La poya : le troupeau monte à l'alpage" } else { "La désalpe : le troupeau redescend, fleuri, cloches au cou" };
        let pres: Vec<u32> = self.clients.iter().filter(|(_, c)| c.ready && c.dim == self.dim && Vec3::from(c.pos).distance(rp) <= 96.0).map(|(k, _)| *k).collect();
        for c in pres {
            self.tell(c, dit, shared::proto::chat::INFO);
        }
    }

    /// Une bete de troupeau marche vers `but`, si rien d'autre ne la tient (une laisse, la panique).
    fn vers(&mut self, id: u32, but: Vec3, allure: f64) {
        if let Some(i) = self.vivante(id) {
            let m = &mut self.mobs[i];
            if m.leash.to.is_none() && m.panic <= 0.0 {
                m.leash.toward = Some((but, allure));
            }
        }
    }

    /// Les reines : une vache d'Herens qui n'a pas encore lutte cette saison defie la reine ; au bout de la lutte, la
    /// plus forte ce jour-la mene le troupeau, la vaincue s'en va. Aucune n'est blessee.
    fn lutte_des_reines(&mut self, t: &mut Troupeau) {
        let jour = self.day;
        let Some((riv, n)) = t.lutte else {
            let reine_herens = self.vivante(t.reine).is_some_and(|i| al::lutteuse(self.mobs[i].skin));
            let rivale = t.membres.iter().copied().find(|id| *id != t.reine && !t.defiees.contains(id) && self.vivante(*id).is_some_and(|i| al::lutteuse(self.mobs[i].skin)));
            match rivale {
                // Une Herens prend la tete d'un troupeau mene par une autre bete, sans lutte.
                Some(r) if !reine_herens => {
                    t.reine = r;
                    t.defiees.push(r);
                }
                Some(r) => t.lutte = Some((r, 0)),
                None => {}
            }
            return;
        };
        let (Some(a), Some(b)) = (self.vivante(t.reine), self.vivante(riv)) else {
            t.lutte = None;
            return;
        };
        let (pa, pb) = (self.mobs[a].pos, self.mobs[b].pos);
        // Elles s'approchent (`n` sous mille) ; une lutte qui ne prend pas s'arrete au bout de trente secondes.
        if n < 1000 {
            t.lutte = if pa.distance(pb) <= 2.2 {
                Some((riv, 1000))
            } else if n < 600 {
                Some((riv, n + 1))
            } else {
                t.defiees.push(riv);
                None
            };
            return;
        }
        // Front contre front : elles se poussent tour a tour, sans un coup.
        let k = n - 1000 + 1;
        let dir = Vec3::new(pb.x - pa.x, 0.0, pb.z - pa.z).normalize_or_zero();
        if k % 10 == 0 {
            let pousse = if (k / 10) % 2 == 0 { dir } else { -dir } * 1.5;
            self.mobs[a].vel += pousse;
            self.mobs[b].vel += pousse;
        }
        if k % 20 == 0 {
            self.sound(case(pa), shared::proto::sound::YAGI, crate::mobs::yagi::S_RAM);
        }
        if k < al::LUTTE {
            t.lutte = Some((riv, n + 1));
            return;
        }
        // La plus forte ce jour-la l'emporte ; la vaincue s'en va, a dix blocs.
        let (gagne, perd, pg, pp) = if al::force(t.reine, jour) >= al::force(riv, jour) { (t.reine, riv, pa, pb) } else { (riv, t.reine, pb, pa) };
        let loin = Vec3::new(pp.x - pg.x, 0.0, pp.z - pg.z).normalize_or_zero();
        let loin = if loin == Vec3::ZERO { Vec3::X } else { loin };
        t.fuites.push((perd, pp + loin * AU_LOIN, self.tick + FUITE));
        t.reine = gagne;
        t.defiees.extend([gagne, perd]);
        t.lutte = None;
        let pres: Vec<u32> = self.clients.iter().filter(|(_, c)| c.ready && c.dim == self.dim && Vec3::from(c.pos).distance(pg) <= 48.0).map(|(k, _)| *k).collect();
        for c in pres {
            self.tell(c, "Combat de reines : la vaincue s'en va, aucune n'est blessée", shared::proto::chat::INFO);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::suisse::betes::*;
    use shared::suisse::contrees as c;
    use shared::terre::SUISSE;
    use std::sync::mpsc;

    fn joueur(srv: &mut Server, pos: Vec3, tient: Option<shared::items::Id>) -> mpsc::Receiver<ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, pos.to_array());
        (c.ready, c.dim, c.sel) = (true, srv.dim, 0);
        c.account = [1; 16];
        c.inv[0] = tient.map(|id| Stack::new(id, 16));
        srv.clients.insert(1, c);
        rx
    }

    fn tient(srv: &Server) -> Option<shared::items::Id> {
        srv.clients.get(&1).and_then(|c| c.inv[0]).map(|s| s.id)
    }

    fn nait(srv: &mut Server, e: shared::mobs::Espece, pos: Vec3) -> u32 {
        srv.spawn_mob(e, pos, 0.0, shared::mobs::max_hp(e));
        srv.mobs.last().unwrap().id
    }

    /// Un pays de montagne dans le ciel : une plaine a 300, une pente d'un bloc tous les trois, un alpage a 310.
    fn montagne() -> Server {
        let mut srv = Server::new(7, None);
        srv.enter(SUISSE);
        for cx in -3..=6 {
            for cz in -3..=3 {
                srv.world.ensure((cx, cz));
            }
        }
        for x in -30..=90 {
            for z in -30..=30 {
                let sol = 300 + (x - 20).clamp(0, 30) / 3;
                for y in 296..=sol {
                    srv.world.set([x, y, z], if y == sol { GRASS } else { DIRT }, 0);
                }
                for y in sol + 1..=sol + 14 {
                    srv.world.set([x, y, z], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        srv.time = 0.25;
        srv
    }

    fn avancer(srv: &mut Server, n: u32, fini: impl Fn(&Server) -> bool) -> u32 {
        for t in 0..n {
            srv.tick += 1;
            srv.tick_leashes();
            srv.tick_alpage();
            srv.tick_mobs();
            if fini(srv) {
                return t;
            }
        }
        n
    }

    /// B5 : un troupeau de trente monte a l'alpage et redescend sans perdre une bete.
    #[test]
    fn un_troupeau_de_trente_monte_et_redescend() {
        let mut srv = montagne();
        let especes = [VACHE_D_HERENS, VACHE_D_HERENS, VACHE_BRUNE, VACHE_BRUNE, VACHE_BRUNE, VACHE_TACHETEE, CHEVRE_COL_NOIR, NEZ_NOIR];
        let ids: Vec<u32> = (0..30).map(|k| nait(&mut srv, especes[k % especes.len()], Vec3::new(-12.5 + (k % 6) as f64 * 2.0, 301.0, -5.5 + (k / 6) as f64 * 2.5))).collect();
        srv.former_troupeaux();
        assert_eq!(srv.alpage.troupeaux.len(), 1);
        assert_eq!(srv.alpage.troupeaux[0].membres.len(), 30);
        let reine = srv.alpage.troupeaux[0].reine;
        assert_eq!(srv.mobs.iter().find(|m| m.id == reine).unwrap().skin, VACHE_D_HERENS, "une Herens mene");
        let la_haut = Vec3::new(70.5, 311.0, 0.5);
        let en_bas = Vec3::new(-6.5, 301.0, 0.5);
        for (s, but, sol) in [(Saison::Poya, la_haut, 310.0), (Saison::Desalpe, en_bas, 300.0)] {
            srv.mener(0, s, but);
            assert_eq!(srv.alpage.troupeaux[0].fleuri, s == Saison::Desalpe);
            let t = avancer(&mut srv, 12_000, |srv| srv.alpage.troupeaux.first().is_some_and(|t| t.route.is_none()));
            assert!(t < 12_000, "{s:?} : le troupeau n'arrive pas");
            let t = &srv.alpage.troupeaux[0];
            assert_eq!((t.membres.len(), t.en_haut, t.fleuri), (30, s == Saison::Poya, false), "{s:?}");
            for id in &ids {
                let m = srv.mobs.iter().find(|m| m.id == *id).expect("aucune bete perdue");
                assert!(m.hp > 0.0 && !m.dead, "{s:?} : une bete morte");
                assert!(plat(m.pos, but) <= RASSEMBLE + ARRIVE && m.pos.y >= sol, "{s:?} : une bete loin du but, en {:?}", m.pos);
            }
        }
    }

    /// Les reines : deux vaches d'Herens luttent, la plus forte mene, la vaincue s'en va ; aucune n'est blessee.
    #[test]
    fn les_reines_luttent_sans_se_blesser() {
        let mut srv = montagne();
        let a = nait(&mut srv, VACHE_D_HERENS, Vec3::new(0.5, 301.0, 0.5));
        let b = nait(&mut srv, VACHE_D_HERENS, Vec3::new(4.5, 301.0, 0.5));
        let autres: Vec<u32> = (0..3).map(|k| nait(&mut srv, VACHE_BRUNE, Vec3::new(-3.5, 301.0, k as f64 * 2.0))).collect();
        srv.former_troupeaux();
        let vue = std::cell::Cell::new(false);
        avancer(&mut srv, 1500, |srv| {
            vue.set(vue.get() || srv.alpage.troupeaux.first().is_some_and(|t| t.lutte.is_some_and(|l| l.1 >= 1000)));
            srv.alpage.troupeaux.first().is_some_and(|t| t.defiees.contains(&a) && t.defiees.contains(&b) && t.lutte.is_none())
        });
        let t = &srv.alpage.troupeaux[0];
        assert!(vue.get(), "elles se sont trouvees front contre front");
        assert!(t.defiees.contains(&a) && t.defiees.contains(&b), "la lutte a eu lieu");
        let gagne = if al::force(a, srv.day) >= al::force(b, srv.day) { a } else { b };
        assert_eq!(t.reine, gagne);
        for id in [a, b].into_iter().chain(autres) {
            let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
            assert_eq!(m.hp, shared::mobs::max_hp(m.skin), "aucune n'est blessee");
        }
    }

    /// Le cor des Alpes : la reine qui l'entend vient au joueur, et le troupeau la suit.
    #[test]
    fn le_cor_appelle_le_troupeau() {
        let mut srv = montagne();
        let _rx = joueur(&mut srv, Vec3::new(30.5, 304.0, 0.5), None);
        for k in 0..5 {
            nait(&mut srv, VACHE_BRUNE, Vec3::new(-8.5 + k as f64 * 2.0, 301.0, 0.5));
        }
        srv.former_troupeaux();
        srv.cor_appelle_le_troupeau(1, Vec3::new(30.5, 304.0, 0.5));
        avancer(&mut srv, 2000, |srv| srv.mobs.iter().all(|m| plat(m.pos, Vec3::new(30.5, 0.0, 0.5)) < 8.0));
        assert!(srv.mobs.iter().all(|m| plat(m.pos, Vec3::new(30.5, 0.0, 0.5)) < 8.0), "le troupeau est venu");
    }

    /// B3 : sous la neige, une bete sans foin ne donne rien ; avec une botte a l'etable, ou du foin donne a la main,
    /// elle donne son lait.
    #[test]
    fn une_bete_nourrie_donne_du_lait_sous_la_neige() {
        let mut srv = montagne();
        // (L'ancienne regle ; la vraie bete a ses essais dans `etable`.)
        srv.game.0[shared::gamerules::VRAI_VIVANT] = 0;
        for x in -3..=3 {
            for z in -3..=3 {
                srv.world.set([x, 300, z], SNOW, 0);
            }
        }
        let _rx = joueur(&mut srv, Vec3::new(1.5, 301.0, 0.5), None);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::BUCKET, 1));
        let vache = nait(&mut srv, VACHE_BRUNE, Vec3::new(0.5, 301.0, 0.5));
        assert!(srv.sous_la_neige(Vec3::new(0.5, 301.0, 0.5)));
        srv.interact(1, vache);
        assert_eq!(tient(&srv), Some(items::BUCKET), "sans foin, pas de lait sous la neige");
        srv.world.set([-2, 301, 2], ap::BOTTE_FOIN, 0);
        srv.interact(1, vache);
        let lait = tient(&srv);
        assert!(matches!(lait, Some(ap::LAIT_PLAINE | ap::LAIT_MONTAGNE | ap::LAIT_ALPAGE)), "{lait:?}");
        // Le foin donne a la main nourrit une autre bete, loin de la botte, pour la journee.
        let chevre = nait(&mut srv, CHEVRE_COL_NOIR, Vec3::new(-20.5, 301.0, 0.5));
        srv.world.set([-21, 300, 0], SNOW, 0);
        srv.clients.get_mut(&1).unwrap().pos = [-19.5, 301.0, 0.5];
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::BUCKET, 1));
        srv.interact(1, chevre);
        assert_eq!(tient(&srv), Some(items::BUCKET));
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(ap::FOIN, 1));
        srv.interact(1, chevre);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::BUCKET, 1));
        srv.interact(1, chevre);
        assert_ne!(tient(&srv), Some(items::BUCKET), "nourrie de foin, elle donne son lait");
        // Hors de la neige, rien ne change.
        let autre = nait(&mut srv, VACHE_BRUNE, Vec3::new(20.5, 301.0, 0.5));
        srv.clients.get_mut(&1).unwrap().pos = [21.5, 301.0, 0.5];
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::BUCKET, 1));
        srv.interact(1, autre);
        assert_ne!(tient(&srv), Some(items::BUCKET));
    }

    /// B3 : la faux couche un pre en andains, qui sechent en foin au sec ; la sonnaille s'accroche au cou.
    #[test]
    fn faucher_et_secher() {
        let mut srv = montagne();
        srv.temps.hasard = Some(1e9);
        srv.world.set([0, 301, 0], TALLGRASS, 0);
        let _rx = joueur(&mut srv, Vec3::new(2.5, 301.0, 2.5), Some(ap::FAUX));
        assert!(srv.faucher(1, [0, 301, 0]));
        let andains = (-1..=1).flat_map(|x| (-1..=1).map(move |z| [x, 301, z])).filter(|p| srv.block_at(*p).0 == ap::ANDAIN).count();
        assert_eq!(andains, 9);
        srv.weather.rain = false;
        for _ in 0..foin::SECHAGE {
            let (b, m) = srv.block_at([0, 301, 0]);
            srv.foin_tick([0, 301, 0], b, m);
        }
        assert_eq!(srv.block_at([0, 301, 0]).0, ap::FOIN_SEC);
        assert!(crate::sim::ticks_randomly(ap::ANDAIN) && crate::sim::ticks_randomly(ap::FOIN_SEC));
        let v = nait(&mut srv, NEZ_NOIR, Vec3::new(3.5, 301.0, 3.5));
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(ap::SONNAILLE, 1));
        srv.interact(1, v);
        assert_eq!(srv.mobs.iter().find(|m| m.id == v).unwrap().head.map(|s| s.id), Some(ap::SONNAILLE));
    }

    /// B2 : un bisse arrose un champ sec a soixante blocs du torrent ; dans les Grandes vallees, la culture attend
    /// l'eau ; la vigne contre un mur de pierres seches, face au sud, pousse deux fois plus vite.
    #[test]
    fn un_bisse_arrose_un_champ_a_soixante_blocs() {
        let (mut srv, p) = crate::champs::essai::champ(SUISSE, c::STEPPE_ROCHEUSE);
        for cx in -6..=1 {
            for cz in -1..=1 {
                srv.world.ensure(((p[0] >> 4) + cx, (p[2] >> 4) + cz));
            }
        }
        let sol = [p[0], p[1] - 1, p[2]];
        srv.world.set(p, ap::SEIGLE, crop_meta(0));
        // La terre labouree seche : rien ne pousse ; mouillee, le seigle pousse.
        srv.world.set(sol, FARMLAND, 0);
        assert_eq!(srv.growth_chance(p, ap::SEIGLE), 0.0, "la culture attend l'eau");
        // Le torrent a soixante blocs, le bisse de lui au champ.
        let torrent = [sol[0] - 60, sol[1], sol[2]];
        for x in torrent[0] - 1..=sol[0] + 1 {
            for z in sol[2] - 6..=sol[2] + 6 {
                for y in sol[1]..sol[1] + 4 {
                    if [x, y, z] != sol && [x, y, z] != p {
                        srv.world.set([x, y, z], AIR, 0);
                    }
                }
                if !(sol[0] - 4..=sol[0] + 4).contains(&x) || !(sol[2] - 4..=sol[2] + 4).contains(&z) {
                    srv.world.set([x, sol[1] - 1, z], STONE, 0);
                }
            }
        }
        srv.world.set(torrent, WATER, 0);
        srv.weather.rain = false;
        srv.tick_farmland(sol, 0);
        assert_eq!(srv.block_at(sol), (FARMLAND, 0), "sans bisse, le champ reste sec");
        for x in torrent[0] + 1..=sol[0] - 3 {
            srv.world.set([x, sol[1], sol[2]], ap::BISSE, 0);
        }
        assert!(srv.bisse_arrose(sol));
        srv.tick_farmland(sol, 0);
        assert_eq!(srv.block_at(sol), (FARMLAND, 7), "le bisse l'arrose");
        assert!(srv.growth_chance(p, ap::SEIGLE) > 0.0);
        // Ailleurs qu'aux Grandes vallees, une terre seche porte encore.
        let (srv2, q) = crate::champs::essai::champ(SUISSE, c::COLLINES_CULTIVEES);
        let mut srv2 = srv2;
        srv2.world.set([q[0], q[1] - 1, q[2]], FARMLAND, 0);
        srv2.world.set(q, ap::ORGE, crop_meta(0));
        assert!(srv2.growth_chance(q, ap::ORGE) > 0.0);
    }

    #[test]
    fn le_mur_de_vigne_double_la_pousse() {
        let (mut srv, p) = crate::champs::essai::champ(SUISSE, c::VIGNES_MURS);
        srv.world.set(p, ap::VIGNE, crop_meta(0));
        let v = srv.vitesse(p, ap::VIGNE);
        assert!(v > 0.0);
        let seche = shared::ishi::block(shared::ishi::PIERRE_SECHE);
        srv.world.set([p[0], p[1], p[2] + 1], seche, 0);
        assert_eq!(srv.vitesse(p, ap::VIGNE), v, "un mur au sud ne chauffe pas");
        srv.world.set([p[0], p[1], p[2] - 1], seche, 0);
        assert_eq!(srv.vitesse(p, ap::VIGNE), v * 2.0);
    }

    /// Les herbes de Suisse cachent les graines de leur contree.
    #[test]
    fn l_herbe_cache_des_graines() {
        let (mut srv, p) = crate::champs::essai::champ(SUISSE, c::ALPAGE);
        srv.dig_tool = None;
        let v: Vec<Stack> = (0..400).filter_map(|_| srv.herbe_suisse(p, TALLGRASS)).collect();
        assert!(v.len() > 10 && v.iter().all(|s| vergers::graines_de_l_herbe(c::ALPAGE).contains(&s.id)), "{v:?}");
        assert!(srv.herbe_suisse(p, STONE).is_none());
    }
}
