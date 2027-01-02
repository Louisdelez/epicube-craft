//! Les objets des deux rives (lots O11 et O12) : ce qu'on ne fait qu'avec une matiere de chaque pays.
//! - le telegraphe des portails et la malle jumelle naissent par paires : le numero de la paire est la parure de l'objet
//!   et du bloc. Ce qu'ils savent vit dans la memoire du pays (`vie`), commune a tous les mondes : un seul des deux
//!   bouts a besoin d'etre charge ;
//! - la montgolfiere monte, descend et suit le vent ; la locomotive du Pacifique tire huit wagons ;
//! - la selle aux deux etriers ajoute neuf cases au harnachement ;
//! - le bain de bois repose, la boite a musique enchaine neuf rekōdo, la table de billes se joue au bon moment.
use super::*;
use crate::mobs::Mob;
use crate::vie::Bout;
use shared::apport as ap;
use shared::blocks::{self as blocks, B};
use shared::chikuonki as ck;
use shared::mobs as mk;
use shared::physics::d::move_body;
use shared::proto::sound;
use shared::terre::Terre;
use shared::usa::meubles::{ALLUME, BAISSE, OUVERT};

/// Les cases d'une malle jumelle.
pub(crate) const MALLE: usize = 27;
/// Un coup de clef du telegraphe, et le silence apres une reception (en ticks).
const COUP: u64 = 20;
const SILENCE: u64 = 6;
/// Les cases de la boite a musique.
const ROULEAUX: usize = 9;
/// L'ecart entre deux wagons du Pacifique, et combien il en tire.
const ATTELAGE: f64 = 1.5;
const WAGONS: usize = 8;

/// Une partie de billes : la table, la balle en cours, le score, quand le lanceur s'est tendu, la bonne force.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Partie {
    pub dim: Terre,
    pub pos: [i32; 3],
    pub bille: u8,
    pub score: u32,
    pub depuis: u64,
    pub cible: u64,
}

/// La force du lanceur : elle monte puis redescend, de 0 a 20.
pub(crate) fn force(ticks: u64) -> u64 {
    let k = ticks % 40;
    if k <= 20 { k } else { 40 - k }
}

/// Les points d'une bille : pleins a la bonne force, la moitie un cran a cote...
pub(crate) fn points(force: u64, cible: u64) -> u32 {
    [100, 60, 40, 25, 10].get(force.abs_diff(cible) as usize).copied().unwrap_or(0)
}

/// Naissent-ils par paires ?
pub(crate) fn jumeau(b: B) -> bool {
    matches!(b, ap::TELEGRAPHE_PORTAILS | ap::MALLE_JUMELLE)
}

/// Un bloc qui garde son numero une fois ramasse : les jumeaux, et la boite a secret avec ce qu'elle tient.
pub(crate) fn numerote(b: B) -> bool {
    jumeau(b) || b == ap::BOITE_SECRET
}

/// Un bloc dont les cases sont celles d'une paire.
pub(crate) fn ouvre_une_paire(b: B) -> bool {
    matches!(b, ap::MALLE_JUMELLE | ap::BOITE_SECRET | ap::POSTE_MONDES)
}

/// Ce que le vent d'ici donne au ballon, en blocs par tick, et la hauteur ou il ne monte plus.
pub(crate) fn vent_d_ici(srv: &Server, p: Vec3) -> ([f64; 2], f64) {
    if srv.dim == shared::terre::GLOBE {
        // Le vrai vent, a cette hauteur ; pas plus vite que le monde ne se charge.
        let v = shared::planete::climat::dans_la_grille(p.x, p.z, srv.air_terre(p).vent).map(|v| v as f64);
        let k = (16.0 / v[0].hypot(v[1]).max(1e-3)).min(1.0) * DT;
        return (v.map(|v| v * k), 7_000.0);
    }
    // Plus haut, le vent est plus fort.
    let elan = 0.14 + 0.22 * ((p.y - 60.0) / 120.0).clamp(0.0, 1.0);
    (shared::ciel::rose(srv.day, srv.time).map(|v| v as f64 * elan), shared::chunk::H as f64 - 24.0)
}

/// Un tick de montgolfiere : `keys`, les touches de qui la mene ; puis ce que dit `vent_d_ici`.
pub(crate) fn ballon(world: &World, m: &mut Mob, keys: Option<u8>, (vent, plafond): ([f64; 2], f64)) {
    use shared::proto::steer::*;
    let mut v = m.vel * DT;
    let monte = keys.is_some_and(|k| k & UP != 0);
    let lache = keys.is_some_and(|k| k & BACK != 0);
    let cible = if monte { 0.16 } else if lache { -0.22 } else if keys.is_some() { -0.015 } else { -0.06 };
    v.y += (cible - v.y) * 0.08;
    if m.on_ground && !monte {
        (v.x, v.z) = (v.x * 0.5, v.z * 0.5);
    } else {
        // On se penche un peu dans le vent.
        let [mut x, mut z] = vent;
        if let Some(k) = keys {
            let t = ((k & LEFT != 0) as i32 - (k & RIGHT != 0) as i32) as f64;
            m.yaw += t * 0.04;
            if k & FORWARD != 0 {
                x += m.yaw.sin() * 0.1;
                z += m.yaw.cos() * 0.1;
            }
        }
        v.x += (x - v.x) * 0.04;
        v.z += (z - v.z) * 0.04;
    }
    if m.pos.y > plafond {
        v.y = v.y.min(0.0);
    }
    m.vel = v / DT;
    let (hw, h) = mk::size(mk::MONTGOLFIERE);
    let r = move_body(world, &mut m.pos, &mut m.vel, hw, h, 0.0, DT);
    m.on_ground = r.on_ground;
}

impl Server {
    // ------------------------------------------------------------------ les paires

    pub(crate) fn nouvelle_paire(&mut self) -> u64 {
        self.vie.paires += 1;
        self.vie.paires
    }

    /// Les piles de deux qui viennent d'etre faites recoivent leur numero : une paire, un numero.
    pub(crate) fn numeroter(&mut self, id: u32) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        for st in c.inv.iter_mut().chain([&mut c.cursor, &mut c.offhand]).flatten() {
            if st.art == 0 && st.n == 2 && jumeau(st.id) {
                self.vie.paires += 1;
                st.art = self.vie.paires;
            }
        }
    }

    /// Le numero d'un jumeau que l'on pose. Deux bouts sans numero, poses l'un apres l'autre par la meme main, vont
    /// ensemble.
    pub(crate) fn paire_posee(&mut self, id: u32, b: B, art: u64) -> u64 {
        if art != 0 {
            return art;
        }
        let cle = format!("{}:{b}", self.compte_de(id).unwrap_or_default());
        match self.vie.entames.remove(&cle) {
            Some(p) => p,
            None => {
                let p = self.nouvelle_paire();
                self.vie.entames.insert(cle, p);
                p
            }
        }
    }

    /// Un telegraphe est pose : son bout rejoint sa paire.
    pub(crate) fn telegraphe_pose(&mut self, pos: [i32; 3], paire: u64) {
        let dim = self.dim;
        let v = self.vie.telegraphes.entry(paire).or_default();
        v.retain(|b| (b.dim, b.pos) != (dim, pos));
        v.push(Bout { dim, pos, ..Default::default() });
    }

    /// Un coup de clef a la main.
    fn telegraphier(&mut self, pos: [i32; 3]) -> bool {
        let (dim, tick) = (self.dim, self.tick);
        let paire = self.world.art(pos);
        let Some(b) = self.vie.telegraphes.get_mut(&paire).and_then(|v| v.iter_mut().find(|b| (b.dim, b.pos) == (dim, pos))) else {
            self.telegraphe_pose(pos, paire);
            return true;
        };
        b.jusqu = tick + COUP;
        self.sound(pos, sound::LEVER, 1);
        true
    }

    /// Chaque tick, les telegraphes de ce monde : celui qui emet lit les contacts autour de lui, celui qui recoit le rend
    /// tout autour. Un bout qui recoit n'ecoute pas : le signal ne tourne jamais en rond.
    fn tick_telegraphes(&mut self) {
        let (dim, tick) = (self.dim, self.tick);
        let ici: Vec<(u64, usize)> = self.vie.telegraphes.iter().flat_map(|(k, v)| v.iter().enumerate().filter(|(_, b)| b.dim == dim).map(|(i, _)| (*k, i))).collect();
        let mut partis = Vec::new();
        for (k, i) in ici {
            let bouts = &self.vie.telegraphes[&k];
            let b = bouts[i].clone();
            let Some((bloc, m)) = self.world.get(b.pos) else { continue };
            if bloc != ap::TELEGRAPHE_PORTAILS {
                partis.push((k, b.pos));
                continue;
            }
            let recoit = bouts.iter().enumerate().any(|(j, o)| j != i && o.appuye);
            let sourd = if recoit { tick + SILENCE } else { b.sourd };
            // La main sur la clef n'est pas un echo : elle passe meme juste apres une reception.
            let appuye = !recoit && (tick < b.jusqu || tick >= sourd && {
                let get = |q: [i32; 3]| self.world.get(q).unwrap_or((blocks::AIR, 0));
                shared::signal::powered(&get, b.pos) > 0
            });
            let neuf = m & 3 | if recoit { ALLUME } else { 0 } | if appuye { BAISSE } else { 0 };
            if neuf != m {
                self.world.set(b.pos, bloc, neuf);
                self.world.signal_dirty = true;
                if recoit && m & ALLUME == 0 {
                    self.sound(b.pos, sound::LEVER, 1);
                }
            }
            if let Some(x) = self.vie.telegraphes.get_mut(&k).and_then(|v| v.get_mut(i)) {
                (x.appuye, x.sourd) = (appuye, sourd);
            }
        }
        for (k, pos) in partis {
            if let Some(v) = self.vie.telegraphes.get_mut(&k) {
                v.retain(|b| (b.dim, b.pos) != (dim, pos));
            }
        }
    }

    /// Ouvre la malle jumelle posee en `pos` : ses cases sont celles de l'autre.
    fn ouvrir_la_malle(&mut self, id: u32, pos: [i32; 3]) -> bool {
        let paire = match self.world.art(pos) {
            0 => {
                let p = self.nouvelle_paire();
                self.world.set_art(pos, p);
                p
            }
            p => p,
        };
        self.ouvrir_la_paire(id, pos, paire, MALLE);
        true
    }

    /// Ouvre en `pos` les `n` cases de cette paire.
    pub(crate) fn ouvrir_la_paire(&mut self, id: u32, pos: [i32; 3], paire: u64, n: usize) {
        let l = self.vie.malles.entry(paire).or_default();
        l.resize(l.len().max(n), None);
        self.open_window(id, Win::Jumelle(pos, paire));
    }

    // ------------------------------------------------------------------ les meubles

    /// Un clic droit sur un meuble des deux rives.
    pub(crate) fn croise_use(&mut self, id: u32, pos: [i32; 3], b: B) -> bool {
        let Some((_, m)) = self.world.get(pos) else { return false };
        match b {
            ap::TELEGRAPHE_PORTAILS => self.telegraphier(pos),
            ap::MALLE_JUMELLE => self.ouvrir_la_malle(id, pos),
            ap::SHOJI_VERRE => {
                let autre = [pos[0], pos[1] + if m & blocks::DOOR_UPPER != 0 { -1 } else { 1 }, pos[2]];
                for q in [pos, autre] {
                    if let Some((_, k)) = self.world.get(q).filter(|x| x.0 == b) {
                        self.world.set(q, b, k & !OUVERT | (m ^ OUVERT) & OUVERT);
                    }
                }
                self.sound(pos, sound::DOOR, (m & OUVERT == 0) as u8);
                true
            }
            // La courtepointe montre un autre de ses seize dessins.
            ap::COURTEPOINTE => {
                self.world.set(pos, b, m & 3 | ((m >> 2) + 1 & 15) << 2);
                self.sound(pos, sound::ZABUTON, 0);
                true
            }
            ap::BOITE_MUSIQUE => {
                if self.clients.get(&id).is_some_and(|c| c.sneaking) {
                    if m & ALLUME != 0 { self.musique_tait(pos) } else { self.musique_joue(pos, 0) };
                    return true;
                }
                let l = self.world.chests.entry(pos).or_default();
                l.resize(l.len().max(ROULEAUX), None);
                self.open_window(id, Win::Chest(pos));
                true
            }
            ap::TABLE_BILLES => self.lancer_la_bille(id, pos),
            _ => false,
        }
    }

    /// Le disque de la case `k` ou d'une case suivante commence ; au bout du rouleau, la boite se tait.
    pub(crate) fn musique_joue(&mut self, pos: [i32; 3], k: usize) {
        let suite = self.world.chests.get(&pos).and_then(|v| (k..v.len()).find_map(|i| v[i].and_then(|s| ck::disc(s.id)).map(|d| (i, d))));
        let Some((i, d)) = suite else { return self.musique_tait(pos) };
        let Some((ap::BOITE_MUSIQUE, m)) = self.world.get(pos) else { return };
        self.world.set(pos, ap::BOITE_MUSIQUE, m | ALLUME);
        self.musiques.insert((self.dim, pos), (i, self.tick + ck::ticks(d)));
        self.sound(pos, sound::CHIKUONKI, d as u8 + 1);
    }

    pub(crate) fn musique_tait(&mut self, pos: [i32; 3]) {
        self.musiques.remove(&(self.dim, pos));
        if let Some((ap::BOITE_MUSIQUE, m)) = self.world.get(pos) {
            self.world.set(pos, ap::BOITE_MUSIQUE, m & !ALLUME);
        }
        self.sound(pos, sound::CHIKUONKI, 0);
    }

    /// La fenetre d'une boite a musique se ferme : garnie, elle se met a jouer.
    pub(crate) fn musique_fermee(&mut self, pos: [i32; 3]) {
        if !self.world.get(pos).is_some_and(|(b, _)| b == ap::BOITE_MUSIQUE) {
            return;
        }
        let rang = self.musiques.get(&(self.dim, pos)).map(|x| x.0);
        let la = rang.is_some_and(|i| self.world.chests.get(&pos).is_some_and(|v| v.get(i).copied().flatten().is_some()));
        if !la {
            self.musique_joue(pos, 0);
        }
    }

    fn tick_musiques(&mut self) {
        let dim = self.dim;
        let finies: Vec<([i32; 3], usize)> = self.musiques.iter().filter(|((d, _), (_, fin))| *d == dim && *fin <= self.tick).map(|((_, p), (i, _))| (*p, *i)).collect();
        for (p, i) in finies {
            self.musique_joue(p, i + 1);
        }
        // Celles qui jouaient quand la partie a ete relancee reprennent au debut.
        if self.tick % 200 == 0 {
            let perdues: Vec<[i32; 3]> = self.world.chests.keys().filter(|p| !self.musiques.contains_key(&(dim, **p)) && self.world.get(**p).is_some_and(|(b, m)| b == ap::BOITE_MUSIQUE && m & ALLUME != 0)).copied().collect();
            for p in perdues {
                self.musique_joue(p, 0);
            }
        }
    }

    // ------------------------------------------------------------------ la table de billes

    /// Un clic tend le lanceur, le suivant le lache : trois billes, et le record de chacun.
    fn lancer_la_bille(&mut self, id: u32, pos: [i32; 3]) -> bool {
        let (dim, tick) = (self.dim, self.tick);
        let cible = self.rng.range(5, 20) as u64;
        let Some(p) = self.parties_de_billes.get(&id).copied().filter(|p| (p.dim, p.pos) == (dim, pos)) else {
            self.parties_de_billes.insert(id, Partie { dim, pos, bille: 1, score: 0, depuis: tick, cible });
            self.sound(pos, sound::BUTTON, 1);
            return true;
        };
        // Le meme clic, tenu, ne lance pas la bille a peine posee.
        if tick < p.depuis + 4 {
            return true;
        }
        let gagne = points(force(tick - p.depuis), p.cible);
        let score = p.score + gagne;
        self.sound(pos, sound::NOTE, 25 * 4 + if gagne >= 100 { 24 } else if gagne > 0 { 14 } else { 2 });
        if p.bille < 3 {
            self.parties_de_billes.insert(id, Partie { bille: p.bille + 1, score, depuis: tick, cible, ..p });
            return true;
        }
        self.parties_de_billes.remove(&id);
        let Some(qui) = self.compte_de(id) else { return true };
        let record = self.vie.billes.get(&qui).copied().unwrap_or(0).max(score);
        self.vie.billes.insert(qui, record);
        self.info(id, &shared::usa::dits::dit("Table de billes : {} points. Ton record : {}.", &[&score.to_string(), &record.to_string()]));
        true
    }

    fn tick_billes(&mut self) {
        if self.tick % 2 != 0 {
            return;
        }
        let (dim, tick) = (self.dim, self.tick);
        let toutes: Vec<(u32, Partie)> = self.parties_de_billes.iter().filter(|(_, p)| p.dim == dim).map(|(i, p)| (*i, *p)).collect();
        for (id, p) in toutes {
            let au_loin = self.clients.get(&id).is_none_or(|c| c.dead || c.dim != dim || Vec3::from(c.pos).distance(Vec3::new(p.pos[0] as f64 + 0.5, p.pos[1] as f64, p.pos[2] as f64 + 0.5)) > 5.0);
            if au_loin || tick > p.depuis + 600 || !self.world.get(p.pos).is_some_and(|(b, _)| b == ap::TABLE_BILLES) {
                self.parties_de_billes.remove(&id);
                continue;
            }
            let f = force(tick - p.depuis);
            let jauge: String = (0..=20).map(|k| if k == f { 'O' } else if k == p.cible { 'X' } else { '-' }).collect();
            self.info(id, &format!("{}/3  {jauge}  {}", p.bille, p.score));
        }
    }

    // ------------------------------------------------------------------ les vehicules et la selle

    /// La locomotive du Pacifique et l'express des cimes tirent les huit wagons qui les suivent.
    pub(crate) fn tirer_les_wagons(&mut self) {
        let tire = |k| matches!(k, mk::LOCO_PACIFIQUE | mk::EXPRESS_CIMES);
        let locos: Vec<usize> = (0..self.mobs.len()).filter(|&i| tire(self.mobs[i].kind) && self.mobs[i].hp > 0.0).collect();
        if locos.is_empty() {
            return;
        }
        let mut pris: HashSet<usize> = HashSet::new();
        for l in locos {
            let mut traine = 0.0;
            let vite = |m: &Mob| Vec3::new(m.vel.x, 0.0, m.vel.z);
            let allure = vite(&self.mobs[l]).length();
            let sens = if allure > 0.05 { vite(&self.mobs[l]) / allure } else { Vec3::new(self.mobs[l].yaw.sin(), 0.0, self.mobs[l].yaw.cos()) };
            let mut devant = l;
            for k in 0..WAGONS {
                let p = self.mobs[devant].pos;
                let suivant = (0..self.mobs.len())
                    .filter(|&j| !pris.contains(&j) && j != l && mk::is_cart(self.mobs[j].kind) && !tire(self.mobs[j].kind) && self.mobs[j].hp > 0.0)
                    .map(|j| (j, self.mobs[j].pos - p))
                    .filter(|(_, d)| d.length() < 2.8 && d.y.abs() < 1.6 && (k > 0 || d.dot(sens) < 0.2))
                    .min_by(|a, b| a.1.length().total_cmp(&b.1.length()));
                let Some((j, d)) = suivant else { break };
                pris.insert(j);
                traine += wagons::poids(&self.world, &self.mobs[j]);
                let loin = d.length();
                let tire = vite(&self.mobs[devant]).length() + (loin - ATTELAGE) * 5.0;
                let plat = Vec3::new(-d.x, 0.0, -d.z).normalize_or_zero();
                let y = self.mobs[j].vel.y;
                self.mobs[j].vel = plat * tire + Vec3::Y * y;
                devant = j;
            }
            // Sa machine les sent tous.
            self.mobs[l].ride.traine = traine;
        }
    }

    /// Ce que les sacoches d'une selle aux deux etriers ajoutent au harnachement suit la selle ; sans elle, leur
    /// contenu tombe au pied de la monture.
    fn tick_sacoches(&mut self) {
        let mut tombe = Vec::new();
        for m in self.mobs.iter().filter(|m| mk::equine(m.kind)) {
            let Some(gear) = self.world.cargo.get_mut(&m.id) else { continue };
            let n = crate::mobs::montures::gear_total(m, gear);
            // (Tant qu'elle a des paniers ou des sacoches, leur liste s'allonge a mesure qu'on les charge.)
            if n > 2 && gear.len() >= n {
                continue;
            }
            if n > gear.len() {
                gear.resize(n, None);
                self.cont_dirty.insert(wagons::cargo_key(m.id));
            } else if n < gear.len() {
                tombe.extend(gear.drain(n..).flatten().map(|st| (m.pos, st)));
                self.cont_dirty.insert(wagons::cargo_key(m.id));
            }
        }
        for (p, st) in tombe {
            self.spawn_drop(p + Vec3::Y, Vec3::Y * 2.0, st, 0.5);
        }
    }

    // ------------------------------------------------------------------ le battement

    /// Qui trempe dans le bain de bois : un point de vie toutes les deux secondes et demie, ni froid ni fatigue.
    fn tick_bains(&mut self) {
        if self.tick % 50 != 0 {
            return;
        }
        let dans: Vec<u32> = self
            .clients
            .iter()
            .filter(|(_, c)| c.dim == self.dim && !c.dead)
            .filter_map(|(id, c)| Some((*id, self.mobs.iter().find(|m| Some(m.id) == c.riding && m.kind == mk::ZABUTON)?.pos)))
            .filter(|(_, p)| self.world.get([p.x.floor() as i32, (p.y - 0.02).floor() as i32, p.z.floor() as i32]).is_some_and(|(b, _)| b == ap::BAIN_BOIS))
            .map(|x| x.0)
            .collect();
        for id in dans {
            if let Some(c) = self.clients.get_mut(&id) {
                c.hp = (c.hp + 1.0).min(c.max_hp());
                (c.rest, c.frozen, c.fire) = (0, 0, 0);
                c.exhaustion = 0.0;
                c.stats_dirty = true;
            }
        }
    }

    pub(crate) fn tick_croisees(&mut self) {
        self.tick_telegraphes();
        self.tick_musiques();
        self.tick_billes();
        self.tick_bains();
        self.tick_sacoches();
    }

    /// Le compost des deux terres : il nourrit neuf cases d'un coup.
    pub(crate) fn composter(&mut self, id: u32, pos: [i32; 3]) -> bool {
        let mut fait = false;
        for k in 0..9 {
            let q = [pos[0] + k % 3 - 1, pos[1], pos[2] + k / 3 - 1];
            for q in [q, [q[0], q[1] + 1, q[2]]] {
                let Some((b, m)) = self.world.get(q) else { continue };
                if (b != blocks::GRASS || q == pos) && self.engraisser(q, b, m) {
                    self.fertilizer_puffs(q);
                    fait = true;
                    break;
                }
            }
        }
        if fait {
            self.consume_held(id);
        }
        fait
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::{AIR, STONE};
    use shared::items::Stack;

    fn joueur(srv: &mut Server, id: u32, pos: [f64; 3]) -> std::sync::mpsc::Receiver<ServerMsg> {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, pos);
        (c.ready, c.dim, c.name, c.account) = (true, srv.dim, format!("J{id}"), [id as u8; 16]);
        srv.clients.insert(id, c);
        rx
    }

    /// Un sol de pierre a la hauteur `y`, de l'air au-dessus.
    fn ground(srv: &mut Server, y: i32) {
        for c in -2..=2 {
            for d in -2..=2 {
                srv.world.ensure((c, d));
            }
        }
        for x in -24..24 {
            for z in -24..24 {
                for k in -1..24 {
                    srv.world.set([x, y + k, z], if k < 0 { STONE } else { AIR }, 0);
                }
            }
        }
        srv.world.updates.clear();
    }

    /// X3 : un signal donne au Japon allume le telegraphe d'Amerique, puis s'eteint ; jamais en rond.
    #[test]
    fn le_telegraphe_porte_le_signal_d_un_pays_a_l_autre() {
        let mut srv = Server::new(7, None);
        let (a, b) = ([4, 200, 4], [9, 200, 9]);
        for (dim, p) in [(shared::gen::SURFACE, a), (shared::terre::USA, b)] {
            srv.enter(dim);
            srv.world.ensure((0, 0));
            srv.world.set(p, ap::TELEGRAPHE_PORTAILS, 0);
            srv.world.set_art(p, 5);
            srv.telegraphe_pose(p, 5);
        }
        let tour = |srv: &mut Server| {
            for dim in [shared::gen::SURFACE, shared::terre::USA] {
                srv.enter(dim);
                srv.tick_telegraphes();
            }
            srv.tick += 1;
        };
        let m = |srv: &mut Server, dim, p| {
            srv.enter(dim);
            srv.world.get(p).unwrap().1
        };
        tour(&mut srv);
        assert_eq!(m(&mut srv, shared::terre::USA, b), 0);
        srv.enter(shared::gen::SURFACE);
        srv.world.set([5, 200, 4], blocks::LEVER, 1);
        tour(&mut srv);
        tour(&mut srv);
        assert_eq!(m(&mut srv, shared::terre::USA, b), ALLUME);
        assert_eq!(m(&mut srv, shared::gen::SURFACE, a), BAISSE);
        srv.enter(shared::gen::SURFACE);
        srv.world.set([5, 200, 4], AIR, 0);
        for _ in 0..3 {
            tour(&mut srv);
        }
        assert_eq!((m(&mut srv, shared::terre::USA, b), m(&mut srv, shared::gen::SURFACE, a)), (0, 0));
        // La clef, a la main, depuis l'autre rive ; puis le silence revient.
        srv.enter(shared::terre::USA);
        srv.telegraphier(b);
        tour(&mut srv);
        tour(&mut srv);
        assert_eq!(m(&mut srv, shared::gen::SURFACE, a), ALLUME);
        for _ in 0..40 {
            tour(&mut srv);
        }
        assert_eq!(m(&mut srv, shared::gen::SURFACE, a), 0);
    }

    /// X4 : deux joueurs dans deux pays ouvrent la meme malle ; ce que l'un prend, l'autre ne l'a plus ; la memoire
    /// s'ecrit et se relit, parures et enchantements compris.
    #[test]
    fn la_malle_jumelle_ne_double_rien() {
        let mut srv = Server::new(7, None);
        let (a, b) = ([4, 200, 4], [9, 200, 9]);
        let _r: Vec<_> = [(1, shared::gen::SURFACE, a), (2, shared::terre::USA, b)]
            .into_iter()
            .map(|(id, dim, p)| {
                srv.enter(dim);
                ground(&mut srv, 200);
                srv.world.set(p, ap::MALLE_JUMELLE, 0);
                srv.world.set_art(p, 3);
                let r = joueur(&mut srv, id, [p[0] as f64 + 0.5, 200.0, p[2] as f64 + 1.5]);
                srv.clients.get_mut(&id).unwrap().dim = dim;
                assert!(srv.ouvrir_la_malle(id, p));
                r
            })
            .collect();
        srv.enter(shared::gen::SURFACE);
        let mut rare = Stack::new(shared::items::DIAMOND, 5);
        rare.art = 0;
        srv.clients.get_mut(&1).unwrap().cursor = Some(rare);
        srv.click(1, SlotRef::Cont(0), false, false);
        assert_eq!(srv.vie.malles[&3][0], Some(rare));
        srv.enter(shared::terre::USA);
        srv.click(2, SlotRef::Cont(0), false, false);
        assert_eq!(srv.clients[&2].cursor, Some(rare));
        srv.enter(shared::gen::SURFACE);
        srv.click(1, SlotRef::Cont(0), false, false);
        assert!(srv.clients[&1].cursor.is_none() && srv.vie.malles[&3].iter().all(|s| s.is_none()));
        let mut epee = Stack::new(shared::items::LEATHER, 1);
        epee.art = 1 << 50 | 7;
        srv.vie.malles.get_mut(&3).unwrap()[4] = Some(epee);
        srv.vie.malles.get_mut(&3).unwrap()[5] = Some(Stack::new(ap::LASSO_PECOS, 1));
        let relu: crate::vie::Vie = serde_json::from_slice(&serde_json::to_vec(&srv.vie).unwrap()).unwrap();
        assert_eq!(relu.malles, srv.vie.malles);
    }

    /// Une paire faite recoit son numero ; deux bouts sans numero vont ensemble, le troisieme en ouvre une autre.
    #[test]
    fn les_jumeaux_vont_par_deux() {
        let mut srv = Server::new(7, None);
        let _r = joueur(&mut srv, 1, [0.5, 200.0, 0.5]);
        let c = srv.clients.get_mut(&1).unwrap();
        c.inv[0] = Some(Stack::new(ap::MALLE_JUMELLE, 2));
        c.inv[1] = Some(Stack::new(ap::TELEGRAPHE_PORTAILS, 2));
        srv.numeroter(1);
        let c = &srv.clients[&1];
        let (x, y) = (c.inv[0].unwrap().art, c.inv[1].unwrap().art);
        assert!(x != 0 && y != 0 && x != y);
        assert_eq!(shared::items::max_stack(ap::MALLE_JUMELLE), 2);
        let p: Vec<u64> = (0..3).map(|_| srv.paire_posee(1, ap::MALLE_JUMELLE, 0)).collect();
        assert!(p[0] == p[1] && p[1] != p[2]);
        assert_eq!(srv.paire_posee(1, ap::MALLE_JUMELLE, 9), 9);
    }

    /// X5 : la montgolfiere monte a la touche, derive avec le vent, redescend seule.
    #[test]
    fn la_montgolfiere_suit_le_vent() {
        let mut srv = Server::new(7, None);
        ground(&mut srv, 200);
        let v = srv.spawn_vehicle(mk::MONTGOLFIERE, Vec3::new(8.0, 200.0, 8.0), 0.0).unwrap();
        let i = srv.mobs.iter().position(|m| m.id == v).unwrap();
        let mut m = srv.mobs.swap_remove(i);
        for _ in 0..60 {
            ballon(&srv.world, &mut m, Some(shared::proto::steer::UP), ([0.1, 0.0], 232.0));
        }
        assert!(m.pos.y > 206.0 && m.pos.x > 9.0, "{:?}", m.pos);
        let haut = m.pos.y;
        for _ in 0..100 {
            ballon(&srv.world, &mut m, None, ([0.0, 0.0], 232.0));
        }
        assert!(m.pos.y < haut - 2.0);
    }

    /// X8 : la locomotive du Pacifique emporte huit wagons, pas neuf.
    #[test]
    fn la_locomotive_tire_huit_wagons() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        for cx in -3..=3 {
            srv.world.ensure((cx, 0));
        }
        for x in -40..40 {
            for y in 200..204 {
                srv.world.set([x, y, 8], AIR, 0);
            }
            srv.world.set([x, 199, 8], STONE, 0);
            srv.world.set([x, 200, 8], blocks::RAIL, 0);
        }
        let loco = srv.spawn_vehicle(mk::LOCO_PACIFIQUE, Vec3::new(-10.0, 200.0, 8.5), 0.0).unwrap();
        for k in 0..9 {
            srv.spawn_vehicle(mk::CART, Vec3::new(-11.5 - 1.5 * k as f64, 200.0, 8.5), 0.0);
        }
        let m = srv.mobs.iter_mut().find(|m| m.id == loco).unwrap();
        m.ride.fuel = 3600;
        m.ride.push = Vec3::X;
        let mut rng = Rng::new(3);
        for _ in 0..170 {
            srv.tirer_les_wagons();
            let mut mobs = std::mem::take(&mut srv.mobs);
            for m in mobs.iter_mut() {
                wagons::cart_tick(&srv.world, m, None, 8.0, &mut rng);
            }
            srv.mobs = mobs;
        }
        let x = |k: usize| srv.mobs[k].pos.x;
        let i = srv.mobs.iter().position(|m| m.id == loco).unwrap();
        assert!(x(i) > 10.0, "{}", x(i));
        let suivis = srv.mobs.iter().filter(|m| m.kind == mk::CART && x(i) - m.pos.x < 14.0).count();
        assert_eq!(suivis, 8, "{:?}", srv.mobs.iter().map(|m| m.pos.x).collect::<Vec<_>>());
    }

    /// X25 : la bonne force vaut cent points ; loin d'elle, rien.
    #[test]
    fn les_billes_se_jouent_au_bon_moment() {
        assert_eq!((force(0), force(20), force(39), points(7, 7), points(8, 7), points(1, 12)), (0, 20, 1, 100, 60, 0));
        let mut srv = Server::new(7, None);
        ground(&mut srv, 200);
        let p = [4, 200, 4];
        srv.world.set(p, ap::TABLE_BILLES, 0);
        let _r = joueur(&mut srv, 1, [4.5, 200.0, 6.0]);
        srv.lancer_la_bille(1, p);
        for _ in 0..3 {
            let q = srv.parties_de_billes[&1];
            srv.tick = q.depuis + q.cible;
            srv.lancer_la_bille(1, p);
        }
        assert_eq!(srv.vie.billes.values().copied().collect::<Vec<_>>(), [300]);
    }

    /// X24 : la boite a musique enchaine ses rekōdo, saute les cases vides et se tait au bout.
    #[test]
    fn la_boite_a_musique_enchaine() {
        let mut srv = Server::new(7, None);
        ground(&mut srv, 200);
        let p = [4, 200, 4];
        srv.world.set(p, ap::BOITE_MUSIQUE, 0);
        let mut v = vec![None; ROULEAUX];
        v[1] = Some(Stack::new(ck::id(3), 1));
        v[6] = Some(Stack::new(ck::id(10), 1));
        srv.world.chests.insert(p, v);
        srv.musique_fermee(p);
        let rang = |srv: &Server| srv.musiques.get(&(srv.dim, p)).map(|x| x.0);
        assert_eq!(rang(&srv), Some(1));
        srv.tick += ck::ticks(3);
        srv.tick_musiques();
        assert_eq!(rang(&srv), Some(6));
        srv.tick += ck::ticks(10);
        srv.tick_musiques();
        assert_eq!((rang(&srv), srv.world.get(p).unwrap().1 & ALLUME), (None, 0));
    }

    /// H10 : la cabine monte a la suivante, puis redescend ; un plafond l'arrete.
    #[test]
    fn l_ascenseur_monte_et_descend() {
        let mut srv = Server::new(7, None);
        ground(&mut srv, 200);
        for y in [200, 204, 208] {
            srv.world.set([4, y, 4], ap::ASCENSEUR, 0);
        }
        srv.world.set([4, 206, 4], STONE, 0);
        let _r = joueur(&mut srv, 1, [4.5, 201.0, 4.5]);
        assert!(srv.prendre_l_ascenseur(1, [4, 200, 4]));
        assert_eq!(srv.clients[&1].pos[1], 209.0, "la cabine bouchee est passee");
        srv.clients.get_mut(&1).unwrap().sneaking = true;
        assert!(srv.prendre_l_ascenseur(1, [4, 208, 4]));
        assert_eq!(srv.clients[&1].pos[1], 201.0);
        assert!(!srv.prendre_l_ascenseur(1, [4, 200, 4]));
    }
}
