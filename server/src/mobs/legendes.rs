//! Les creatures de legende des USA (lots V16 et V17) : chacune se conduit comme son conte.
//!
//! Les betes des bucherons (d'apres William T. Cox, 1910) :
//! - le jackalope repete, deux secondes plus tard, ce que disent les joueurs a portee de voix ;
//! - le squonk, si laid qu'il pleure toute la nuit : frappe ou pris au lasso, il fond en larmes, et ses larmes soignent ;
//! - le hidebehind ne se montre jamais de face : qui se retourne le voit filer derriere un tronc ; il frappe dans le dos ;
//! - le splintercat fracasse les arbres a la recherche de miel ; le chat-cactus boit aux cactus la nuit, puis danse ;
//! - le hugag n'a pas de genoux : il dort appuye contre un arbre, et tombe si l'on coupe l'arbre ;
//! - le wampus bondit, et bondit encore en l'air.
//!
//! Les rares :
//! - le Cavalier sans tete charge les voyageurs la nuit, et ne passe pas un pont couvert : il y jette sa tete, et
//!   disparait ;
//! - le Diable du New Jersey crie, plonge, vole un plat ; le snallygaster plonge et frappe de son bec de fer ;
//! - le Bigfoot fuit toujours, et laisse ses empreintes ;
//! - l'automate d'acier garde les coffres des banques ; l'homme-papillon parait la veille d'un orage, et ne frappe pas.
use super::*;
use shared::gen::Pays;
use shared::proto::sound as son;
use shared::usa::betes::*;
use shared::usa::contrees::*;
use shared::usa::faune::{self as carac, geste};
use shared::woods;

type Joueur = (u32, Vec3, Option<shared::items::Id>, bool);
type Pas = Option<(Vec3, Option<Vec3>)>;

/// Ce que le pays retient des legendes pendant la partie.
#[derive(Default)]
pub(crate) struct Legendes {
    /// Ce que les jackalopes vont repeter : quand, d'ou, quoi.
    echos: Vec<(u64, Vec3, String)>,
    /// L'homme-papillon a deja annonce l'orage qui vient.
    annonce: bool,
    /// La barre de vie montree.
    pub(super) barre: Option<(shared::terre::Terre, shared::mobs::Espece)>,
    /// Le dernier soir ou l'on a cherche la Baleine blanche.
    pub(super) soir: Option<u64>,
}

fn plat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}

fn milieu(q: [i32; 3]) -> Vec3 {
    Vec3::new(q[0] as f64 + 0.5, q[1] as f64, q[2] as f64 + 0.5)
}

/// Le tronc le plus proche, a `r` blocs au plus, a hauteur de pieds ; `sauvage` : celui d'un arbre que personne n'a pose.
pub(crate) fn tronc(w: &World, p: Vec3, r: i32, sauvage: bool) -> Option<[i32; 3]> {
    let o = cell(p);
    let mut v: Vec<[i32; 3]> = (-r..=r)
        .flat_map(|x| (-r..=r).map(move |z| (x, z)))
        .filter_map(|(x, z)| (-2..=2).map(|y| [o[0] + x, o[1] + y, o[2] + z]).find(|q| w.get(*q).is_some_and(|(b, _)| woods::is_log(b)) && w.get([q[0], q[1] + 1, q[2]]).is_some_and(|(b, _)| woods::is_log(b))))
        .collect();
    v.sort_by(|a, b| milieu(*a).distance(p).total_cmp(&milieu(*b).distance(p)));
    v.into_iter().find(|q| !sauvage || arbre(w, *q))
}

/// Ce tronc porte-t-il un feuillage que personne n'a pose ?
fn arbre(w: &World, q: [i32; 3]) -> bool {
    let haut = (0..40).take_while(|k| w.get([q[0], q[1] + k, q[2]]).is_some_and(|(b, _)| woods::is_log(b))).last().unwrap_or(0);
    (-1..=1).any(|x| (-1..=1).any(|z| (-1..=1).any(|y| w.get([q[0] + x, q[1] + haut + y, q[2] + z]).is_some_and(|(b, m)| woods::is_leaves(b) && m & woods::LEAF_WILD != 0))))
}

/// Un pont couvert : un toit au-dessus de la tete, de l'eau sous le plancher.
pub(crate) fn pont_couvert(w: &World, p: Vec3) -> bool {
    let o = cell(p);
    let toit = (2..9).any(|k| w.get([o[0], o[1] + k, o[2]]).is_some_and(|(b, m)| blocks::solid(b, m) && !woods::is_leaves(b)));
    toit && (1..14).any(|k| w.water([o[0], o[1] - k, o[2]]))
}

/// L'orage est-il pour bientot (au plus six minutes) ?
fn veille_d_orage(w: &crate::meteo::Weather) -> bool {
    if w.rain && w.thunder || w.clear_t > 0 || w.rain_t == 0 || w.thunder_t == 0 {
        return false;
    }
    // La pluie dure au moins dix minutes, le tonnerre trois.
    let (pluie, tonnerre) = (if w.rain { 0 } else { w.rain_t }, if w.thunder { 0 } else { w.thunder_t });
    let ensemble = match (w.rain, w.thunder) {
        (true, _) => tonnerre < w.rain_t,
        (_, true) => pluie < w.thunder_t,
        _ => tonnerre - pluie < 12_000 && pluie - tonnerre < 3_600,
    };
    ensemble && pluie.max(tonnerre) < 7_200
}

/// Ceux que l'on ne croise qu'une nuit sur trois ou quatre : l'espece, les contrees, la chance a chaque essai (un toutes
/// les trente secondes), la nuit seulement, et sa hauteur.
const RARES: [(shared::mobs::Espece, &[Pays], f64, bool, f64); 4] = [
    (CAVALIER, &[NOUVELLE_ANGLETERRE, BLANCHES, CHENES], 0.03, true, 0.0),
    (DIABLE_JERSEY, &[PINEDE], 0.05, true, 14.0),
    (SNALLYGASTER, &[CORNOUILLERS, FUMANTES], 0.04, true, 16.0),
    (BIGFOOT, &[FORET_PLUVIALE, CASCADES, COTE_DES_SEQUOIAS, SAPINS_NOIRS], 0.03, false, 0.0),
];
/// La ou parait l'homme-papillon : la vallee de l'Ohio et ses voisines.
const OHIO: [Pays; 4] = [CHENES, CORNOUILLERS, FUMANTES, BLANCHES];

/// Ce que dit une creature a qui la voit pour la premiere fois (voir `carnet`).
impl Server {
    /// Une ligne dite tout haut : les jackalopes alentour la repeteront.
    pub(crate) fn ecouter(&mut self, id: u32, text: &str) {
        let Some((dim, p)) = self.clients.get(&id).map(|c| (c.dim, Vec3::from(c.pos))) else { return };
        if dim != self.dim {
            return;
        }
        let Some(la) = self.mobs.iter().filter(|m| m.skin == JACKALOPE && m.hp > 0.0 && m.pos.distance(p) < 24.0).map(|m| m.pos).min_by(|a, b| a.distance(p).total_cmp(&b.distance(p))) else { return };
        let dit: String = text.chars().take(80).collect();
        if self.legendes.echos.len() < 8 {
            self.legendes.echos.push((self.tick + 45, la, dit));
        }
    }

    /// Chaque tick du pays : les voix des jackalopes, l'homme-papillon, les rares, la Baleine blanche, les barres de vie.
    pub(crate) fn tick_legendes(&mut self) {
        for (_, la, dit) in self.legendes.echos.extract_if(.., |e| e.0 <= self.tick).collect::<Vec<_>>() {
            let texte = shared::usa::dits::dit("Une petite voix, dans l'herbe : « {} »", &[&dit]);
            for (id, _) in self.presents().into_iter().filter(|x| x.1.distance(la) < 32.0) {
                self.tell(id, &texte, shared::proto::chat::INFO);
            }
            self.sound(cell(la), son::BETE, son::BETE_SIFFLE);
        }
        if self.tick % 40 == 7 {
            self.reveiller_la_machine();
        }
        if self.tick % 600 != 211 || !self.spawning {
            return;
        }
        self.la_veille();
        if self.rules.difficulty != shared::rules::PEACEFUL && self.game.on(shared::gamerules::SPAWN_MONSTERS) {
            self.les_rares();
            self.la_baleine_monte();
        }
    }

    /// La machine a vapeur se reveille quand on entre dans sa salle (voir `donjons::tunnel`) ; vaincue, elle attend huit
    /// jours avant d'etre remontee.
    fn reveiller_la_machine(&mut self) {
        if self.rules.difficulty == shared::rules::PEACEFUL || self.mobs.iter().any(|m| m.skin == MARTEAU_VAPEUR) {
            return;
        }
        let seed = self.world.graine();
        for (id, p) in self.presents() {
            let Some(s) = shared::usa::donjons::salle_du_marteau(seed, p.x as i32, p.z as i32) else { continue };
            let la = milieu(s);
            if plat(p - la).length() > 11.0 || (p.y - la.y).abs() > 6.0 || self.clients.get(&id).is_none_or(|c| c.dead) {
                continue;
            }
            let cle = format!("{} {}", s[0] >> 7, s[2] >> 7);
            if self.vie.tunnels.get(&cle).is_some_and(|j| self.day < j + 8) || !self.fits(MARTEAU_VAPEUR, la) {
                continue;
            }
            self.spawn_mob(MARTEAU_VAPEUR, la, 0.0, mk::max_hp(MARTEAU_VAPEUR));
            self.sound(s, son::BETE, son::BETE_VAPEUR);
            for (q, _) in self.presents().into_iter().filter(|x| x.1.distance(la) < 48.0) {
                self.tell(q, &shared::usa::dits::dit("Au fond de la salle, un feu se rallume. La machine se met en marche.", &[]), shared::proto::chat::INFO);
            }
            return;
        }
    }

    /// L'homme-papillon, la veille d'un orage : une fois par orage, a un joueur dehors.
    fn la_veille(&mut self) {
        if !veille_d_orage(&self.weather) {
            self.legendes.annonce = false;
            return;
        }
        if self.legendes.annonce {
            return;
        }
        let seed = self.world.graine();
        for (id, p) in self.presents() {
            if !OHIO.contains(&shared::gen::pays_at(seed, p.x as i32, p.z as i32)) {
                continue;
            }
            if self.faire_paraitre(HOMME_PAPILLON, p, 18.0..26.0, 7.0) {
                self.legendes.annonce = true;
                self.tell(id, &shared::usa::dits::dit("Deux yeux rouges vous regardent, là-haut. Un orage vient.", &[]), shared::proto::chat::INFO);
                return;
            }
        }
    }

    fn les_rares(&mut self) {
        let (seed, jour, fete) = (self.world.graine(), self.is_day(), self.halloween());
        for (_, p) in self.presents() {
            let pays = shared::gen::pays_at(seed, p.x as i32, p.z as i32);
            for (e, ou, chance, nuit, haut) in RARES {
                let chance = if fete && e == CAVALIER { 0.5 } else { chance };
                if nuit && jour || !ou.contains(&pays) || self.mobs.iter().any(|m| m.skin == e && m.pos.distance(p) < 300.0) || !self.rng.chance(chance) {
                    continue;
                }
                if self.faire_paraitre(e, p, 30.0..52.0, haut) && e == CAVALIER {
                    self.sound(cell(p), son::BETE, son::BETE_GALOP);
                }
            }
        }
    }

    /// Fait naitre `e` autour de `p`, dehors, a `haut` blocs du sol. Faux : pas de place.
    pub(crate) fn faire_paraitre(&mut self, e: shared::mobs::Espece, p: Vec3, loin: std::ops::Range<f64>, haut: f64) -> bool {
        for _ in 0..24 {
            let (a, r) = (self.rng.d() * std::f64::consts::TAU, loin.start + self.rng.d() * (loin.end - loin.start));
            let (x, z) = ((p.x + a.sin() * r).floor() as i32, (p.z + a.cos() * r).floor() as i32);
            let Some(sol) = self.world.column_find(x, z, |b, m| b == WATER || blocks::solid(b, m) && !woods::is_leaves(b)) else { continue };
            if self.world.water([x, sol, z]) && haut == 0.0 || (sol as f64 - p.y).abs() > 24.0 {
                continue;
            }
            let pos = Vec3::new(x as f64 + 0.5, sol as f64 + 1.0 + haut, z as f64 + 0.5);
            if self.fits(e, pos) {
                self.spawn_mob(e, pos, a, mk::max_hp(e));
                return true;
            }
        }
        false
    }

    /// Une empreinte geante derriere le Bigfoot, sur la terre, la neige ou le sable ; le temps l'efface (`random_tick`).
    pub(crate) fn empreinte(&mut self, p: Vec3, yaw: f64) {
        let q = cell(p);
        let sol = self.world.get([q[0], q[1] - 1, q[2]]).map_or(AIR, |x| x.0);
        let meuble = matches!(sol, GRASS | DIRT | SAND | SNOW | GRAVEL) || shared::apport::terre(sol) || shared::apport::tombe(sol);
        if meuble && self.world.get(q).is_some_and(|x| x.0 == AIR) {
            let sens = shared::signal::index4([yaw.sin(), 0.0, yaw.cos()]);
            self.world.set(q, shared::apport::EMPREINTE, sens);
        }
    }

    /// Le temps passe sur une empreinte.
    pub(crate) fn efface_empreinte(&mut self, p: [i32; 3]) {
        if self.arrive(shared::temps::EMPREINTE) || self.weather.rain || self.world.get([p[0], p[1] - 1, p[2]]).is_some_and(|x| x.0 == AIR) {
            self.world.set(p, AIR, 0);
        }
    }

    /// Le Diable du New Jersey prend un plat dans le sac de `id`.
    pub(crate) fn diable_vole(&mut self, mob: u32, id: u32) -> bool {
        let Some(c) = self.clients.get_mut(&id).filter(|c| !c.dead && shared::rules::touches(c.mode)) else { return false };
        let Some(k) = (0..c.inv.len()).find(|k| c.inv[*k].is_some_and(|s| items::food(s.id).is_some())) else { return false };
        let Some(pris) = c.inv[k] else { return false };
        c.inv[k] = (pris.n > 1).then_some(Stack { n: pris.n - 1, ..pris });
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob) {
            (m.am.faune.vol, m.am.faune.garde) = (Some(Stack { n: 1, ..pris }), 1200);
        }
        let quoi = items::name(pris.id);
        self.info(id, &shared::usa::dits::dit("Le Diable vous a pris : {}", &[&quoi]));
        true
    }

    /// Ce qu'un joueur voit au bout de sa longue-vue.
    pub(crate) fn barre_des_boss(&mut self) {
        let boss: Vec<(shared::mobs::Espece, Vec3, f64)> = self.mobs.iter().filter(|m| carac::boss(m.skin) && m.hp > 0.0).map(|m| (m.skin, m.pos, m.hp / m.max_hp())).collect();
        if boss.is_empty() {
            if let Some((_, e)) = self.legendes.barre.filter(|b| b.0 == self.dim) {
                self.legendes.barre = None;
                self.broadcast(ServerMsg::Boss { hp: None, kind: e }, None);
            }
            return;
        }
        if self.tick % 10 != 0 {
            return;
        }
        for c in self.clients.values().filter(|c| c.ready && c.dim == self.dim) {
            let me = Vec3::from(c.pos);
            let pres = boss.iter().filter(|b| b.1.distance(me) <= 64.0).min_by(|a, b| a.1.distance(me).total_cmp(&b.1.distance(me)));
            c.send(ServerMsg::Boss { hp: pres.map(|b| b.2.clamp(0.0, 1.0)), kind: pres.map_or(boss[0].0, |b| b.0) });
        }
        self.legendes.barre = Some((self.dim, boss[0].0));
    }
}

impl crate::tour::Tour<'_> {
    fn voix(&mut self, m: &Mob, k: u8) {
        self.sound(cell(m.pos), son::BETE, k);
    }

    /// Le plus proche des joueurs que l'on peut attaquer.
    pub(super) fn voyageur(&self, m: &Mob, players: &[Joueur], loin: f64) -> Option<(u32, Vec3, f64)> {
        players.iter().filter(|p| !p.3).map(|p| (p.0, p.1, p.1.distance(m.pos))).filter(|p| p.2 < loin).min_by(|a, b| a.2.total_cmp(&b.2))
    }

    /// Au grand jour, une creature de la nuit s'en va.
    pub(super) fn partie_au_jour(&mut self, m: &mut Mob, day: bool) -> bool {
        if day && !m.pet.kept && m.name.is_none() && self.srv.fits(m.skin, m.pos) && self.rng.range(0, 60) == 0 {
            let c = cell(m.pos);
            m.dead = self.srv.top_solid(c[0], c[2]).is_none_or(|top| top < c[1] + 1 || self.srv.world.get([c[0], top, c[2]]).is_some_and(|(b, _)| woods::is_leaves(b)));
        }
        m.dead
    }

    /// Celles qui marchent. Rien : elle fait comme les autres betes (voir `faune_step`).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn legende_step(&mut self, m: &mut Mob, players: &[Joueur], speed: f64, day: bool, difficulty: u8, paths: &mut u32, acts: &mut Vec<Act>) -> Pas {
        if !carac::legende(m.skin) || m.seat.is_some() {
            return None;
        }
        let frappee = m.hp < m.am.faune.vie;
        let r = match m.skin {
            SQUONK => self.squonk(m, frappee, day, acts),
            HIDEBEHIND => self.hidebehind(m, players, speed, day, difficulty, paths, acts),
            SPLINTERCAT => self.splintercat(m, speed, difficulty, paths),
            CHAT_CACTUS => self.chat_cactus(m, players, frappee, speed, day, difficulty, paths, acts),
            HUGAG => self.hugag(m, frappee, speed, day, difficulty, paths),
            WAMPUS => self.wampus(m, players, speed, day, difficulty, paths, acts),
            CAVALIER => self.cavalier(m, players, speed, day, difficulty, paths, acts),
            BIGFOOT => self.bigfoot(m),
            AUTOMATE => self.automate(m, players, frappee, speed, difficulty, paths, acts),
            MARTEAU_VAPEUR => self.marteau_step(m, players, speed, difficulty, paths, acts),
            _ => self.rare_step(m, players, speed, day, difficulty, paths, acts),
        };
        if r.is_some() {
            m.am.faune.vie = m.hp;
        }
        r
    }

    /// Le squonk : frappe ou attrape, il fond en larmes ; la nuit, il pleure ; le jour, il se cache et dort.
    fn squonk(&mut self, m: &mut Mob, frappee: bool, day: bool, acts: &mut Vec<Act>) -> Pas {
        if m.leash.to.is_some() {
            m.am.faune.garde += 1;
        }
        if frappee && m.am.faune.vie > 0.0 || m.am.faune.garde > 50 {
            let n = 1 + self.rng.range(0, 2) as u8;
            acts.push(Act::Drop(m.pos + Vec3::Y * 0.3, Stack::new(shared::apport::LARMES_SQUONK, n)));
            acts.push(Act::Send(ServerMsg::Particles { kind: 19, pos: (m.pos + Vec3::Y * 0.3).to_array(), delta: [0.3, 0.2, 0.3], speed: 0.1, count: 40 }));
            self.sound(cell(m.pos), son::SPLASH, 0);
            m.dead = true;
            return None;
        }
        if day {
            if m.panic <= 0.0 && m.am.faune.reste <= 1 {
                (m.am.faune.geste, m.am.faune.reste) = (geste::COUCHE, 40);
            }
            return (m.am.faune.geste == geste::COUCHE && m.panic <= 0.0).then_some((Vec3::ZERO, None));
        }
        if m.am.faune.geste == geste::PLEURE {
            if m.am.faune.reste % 15 == 0 {
                acts.push(Act::Send(ServerMsg::Particles { kind: 6, pos: (m.pos + Vec3::Y * 0.6).to_array(), delta: [0.2, 0.1, 0.2], speed: 0.0, count: 3 }));
            }
            return (m.panic <= 0.0).then_some((Vec3::ZERO, None));
        }
        if m.am.faune.repos <= 0 && m.panic <= 0.0 {
            (m.am.faune.geste, m.am.faune.reste, m.am.faune.repos) = (geste::PLEURE, 90, 260 + self.rng.range(0, 160));
            self.voix(m, son::BETE_PLEURE);
        }
        None
    }

    /// Le hidebehind : vu, il file derriere le tronc le plus proche ; pas vu, il approche, et frappe dans le dos.
    #[allow(clippy::too_many_arguments)]
    fn hidebehind(&mut self, m: &mut Mob, players: &[Joueur], speed: f64, day: bool, difficulty: u8, paths: &mut u32, acts: &mut Vec<Act>) -> Pas {
        let rien = Some((Vec3::ZERO, None));
        if self.partie_au_jour(m, day) {
            return rien;
        }
        let Some((id, p, d)) = self.voyageur(m, players, 28.0) else {
            m.target = None;
            return Some((m.wander * speed * 0.5, None));
        };
        let face = Some(plat(p - m.pos).normalize_or_zero());
        let vu = self.regarde(id, m.pos) && shared::path::sees(&self.srv.world, p + Vec3::Y * 1.62, m.pos + Vec3::Y * 1.6);
        if vu {
            if m.am.faune.coup <= 0 {
                m.am.faune.coup = 12;
                // L'autre cote d'un tronc, vu du joueur.
                if let Some(q) = self.cachette(m, p) {
                    m.pos = q;
                    m.vel = Vec3::ZERO;
                    m.am.faune.bloquee = 0;
                    return Some((Vec3::ZERO, face));
                }
            }
            // Pas d'arbre : il recule dans le noir.
            return Some((-face.unwrap_or(Vec3::X) * speed * 1.4, face));
        }
        if d < m.dims().0 + 1.2 && self.mord(m, id, p, acts) {
            m.am.faune.coup = 45;
            self.voix(m, son::BETE_GRONDE);
            return Some((-face.unwrap_or(Vec3::X) * speed, face));
        }
        Some((steer(&self.srv.world, m, p, speed * 0.9, difficulty, &mut self.rng, paths), face))
    }

    /// Une place derriere un tronc, vue de `p`.
    fn cachette(&self, m: &Mob, p: Vec3) -> Option<Vec3> {
        let w = &self.srv.world;
        let o = cell(m.pos);
        let mut v = Vec::new();
        for (x, z) in (-10..=10).flat_map(|a| (-10..=10).map(move |b| (a, b))) {
            let Some(t) = (-2..=2).map(|y| [o[0] + x, o[1] + y, o[2] + z]).find(|q| w.get(*q).is_some_and(|(b, _)| woods::is_log(b))) else { continue };
            let q = milieu(t);
            if q.distance(p) < 3.0 {
                continue;
            }
            let derriere = q + plat(q - p).normalize_or_zero() * 1.15;
            for dy in [0.0, -1.0, 1.0] {
                let la = derriere + Vec3::Y * dy;
                let sol = cell(la - Vec3::Y * 0.5);
                if self.srv.fits(m.skin, la) && w.get(sol).is_some_and(|(b, bm)| blocks::solid(b, bm)) {
                    v.push(la);
                    break;
                }
            }
        }
        v.into_iter().min_by(|a, b| a.distance(m.pos).total_cmp(&b.distance(m.pos)))
    }

    /// Le splintercat : toutes les deux minutes, il charge un arbre et le fend.
    fn splintercat(&mut self, m: &mut Mob, speed: f64, difficulty: u8, paths: &mut u32) -> Pas {
        if m.am.faune.proie.is_some() || m.panic > 0.0 || m.age < 0.0 || m.leash.to.is_some() {
            return None;
        }
        if let Some((la, t)) = m.am.faune.but {
            let q = cell(la);
            if t <= 0 || !self.srv.world.get(q).is_some_and(|(b, _)| woods::is_log(b)) {
                (m.am.faune.but, m.am.faune.repos) = (None, 600);
                return None;
            }
            m.am.faune.but = Some((la, t - 1));
            let face = plat(la - m.pos);
            if face.length() > m.dims().0 + 0.95 {
                return Some((steer(&self.srv.world, m, la, speed * mk::pace(1.9), difficulty, &mut self.rng, paths), Some(face.normalize_or_zero())));
            }
            (m.am.faune.but, m.am.faune.repos) = (None, 2400);
            self.plus(move |s| s.fendre(q));
            m.vel = -face.normalize_or_zero() * 5.0 + Vec3::Y * 4.0;
            return Some((Vec3::ZERO, Some(face.normalize_or_zero())));
        }
        if m.am.faune.repos <= 0 && (self.srv.tick + m.id as u64).is_multiple_of(40) && self.srv.game.on(shared::gamerules::MOB_GRIEFING) {
            match tronc(&self.srv.world, m.pos, 12, true) {
                Some(q) => m.am.faune.but = Some((milieu(q), 240)),
                None => m.am.faune.repos = 400,
            }
        }
        None
    }

    /// Le chat-cactus : il dort le jour, boit la nuit au cactus, puis danse ; ses epines piquent qui le frappe.
    #[allow(clippy::too_many_arguments)]
    fn chat_cactus(&mut self, m: &mut Mob, players: &[Joueur], frappee: bool, speed: f64, day: bool, difficulty: u8, paths: &mut u32, acts: &mut Vec<Act>) -> Pas {
        if frappee {
            if let Some((id, p, _)) = m.slayer.and_then(|s| players.iter().find(|p| p.0 == s.0)).map(|p| (p.0, p.1, 0.0)).filter(|p| p.1.distance(m.pos) < 3.5) {
                acts.push(Act::Hurt(id, 1.0, plat(p - m.pos).normalize_or_zero() * 2.0, m.id));
            }
            (m.am.faune.geste, m.am.faune.reste, m.am.faune.but) = (0, 0, None);
            return None;
        }
        if m.am.faune.proie.is_some() || m.panic > 0.0 || m.love > 0.0 || m.age < 0.0 || m.leash.to.is_some() || self.voyageur(m, players, 4.0).is_some() {
            return None;
        }
        if day {
            (m.am.faune.geste, m.am.faune.reste) = (geste::COUCHE, 10);
            return Some((Vec3::ZERO, None));
        }
        match m.am.faune.geste {
            geste::DRESSE => {
                if m.am.faune.reste == 1 {
                    (m.am.faune.geste, m.am.faune.reste, m.am.faune.repos) = (geste::DANSE, 220, 1400);
                    self.voix(m, son::BETE_MIAULE);
                }
                let face = m.am.faune.but.map(|b| plat(b.0 - m.pos).normalize_or_zero());
                return Some((Vec3::ZERO, face));
            }
            geste::DANSE => {
                m.am.faune.but = None;
                let a = self.srv.tick as f64 * 0.16;
                if m.on_ground && self.srv.tick % 16 == 0 {
                    m.vel.y = 5.0;
                }
                return Some((Vec3::new(a.sin(), 0.0, a.cos()) * 1.2, Some(Vec3::new((a * 2.0).sin(), 0.0, (a * 2.0).cos()))));
            }
            _ => {}
        }
        if let Some((la, t)) = m.am.faune.but {
            m.am.faune.but = (t > 0).then_some((la, t - 1));
            let d = plat(la - m.pos);
            if d.length() > 1.25 {
                return Some((steer(&self.srv.world, m, la, speed, difficulty, &mut self.rng, paths), None));
            }
            (m.am.faune.geste, m.am.faune.reste) = (geste::DRESSE, 80);
            self.voix(m, son::BETE_RONGE);
            return Some((Vec3::ZERO, Some(d.normalize_or_zero())));
        }
        if m.am.faune.repos <= 0 && (self.srv.tick + m.id as u64).is_multiple_of(40) {
            let o = cell(m.pos);
            let w = &self.srv.world;
            let la = (-9..=9)
                .flat_map(|x| (-9..=9).flat_map(move |z| (-2..=2).map(move |y| [o[0] + x, o[1] + y, o[2] + z])))
                .filter(|q| w.get(*q).is_some_and(|(b, _)| b == blocks::CACTUS || shared::apport::cactus_de(b)))
                .min_by(|a, b| milieu(*a).distance(m.pos).total_cmp(&milieu(*b).distance(m.pos)));
            match la {
                Some(q) => m.am.faune.but = Some((milieu(q), 260)),
                None => m.am.faune.repos = 300,
            }
        }
        None
    }

    /// Le hugag : la nuit, il va s'appuyer contre un arbre ; qu'on le coupe, et il tombe.
    fn hugag(&mut self, m: &mut Mob, frappee: bool, speed: f64, day: bool, difficulty: u8, paths: &mut u32) -> Pas {
        if m.age < 0.0 || m.panic > 0.0 || frappee || m.leash.to.is_some() {
            if frappee {
                (m.am.faune.geste, m.am.faune.but) = (0, None);
            }
            return None;
        }
        if m.am.faune.geste == geste::COUCHE {
            return Some((Vec3::ZERO, None));
        }
        let Some((la, t)) = m.am.faune.but else {
            if !day && m.am.faune.repos <= 0 && (self.srv.tick + m.id as u64).is_multiple_of(40) {
                match tronc(&self.srv.world, m.pos, 12, false) {
                    Some(q) => m.am.faune.but = Some((milieu(q), 400)),
                    None => m.am.faune.repos = 400,
                }
            }
            return None;
        };
        let debout = self.srv.world.get(cell(la)).is_some_and(|(b, _)| woods::is_log(b));
        let d = plat(la - m.pos);
        if m.am.faune.geste == geste::ADOSSE {
            if !debout {
                // L'arbre est parti : il tombe sur le flanc, et met dix secondes a se relever.
                (m.am.faune.geste, m.am.faune.reste, m.am.faune.but, m.am.faune.repos) = (geste::COUCHE, 200, None, 600);
                self.voix(m, son::BETE_GRONDE);
                return Some((Vec3::ZERO, None));
            }
            if day {
                (m.am.faune.geste, m.am.faune.but) = (0, None);
                return None;
            }
            m.am.faune.reste = 10;
            // Le flanc contre l'ecorce.
            return Some((Vec3::ZERO, Some(Vec3::new(d.z, 0.0, -d.x).normalize_or_zero())));
        }
        if day || t <= 0 || !debout {
            (m.am.faune.but, m.am.faune.repos) = (None, 400);
            return None;
        }
        m.am.faune.but = Some((la, t - 1));
        if d.length() < m.dims().0 + 0.75 {
            (m.am.faune.geste, m.am.faune.reste) = (geste::ADOSSE, 10);
            return Some((Vec3::ZERO, None));
        }
        Some((steer(&self.srv.world, m, la, speed, difficulty, &mut self.rng, paths), None))
    }

    /// Le wampus : il court, bondit a six blocs, et bondit encore en l'air.
    #[allow(clippy::too_many_arguments)]
    fn wampus(&mut self, m: &mut Mob, players: &[Joueur], speed: f64, day: bool, difficulty: u8, paths: &mut u32, acts: &mut Vec<Act>) -> Pas {
        if self.partie_au_jour(m, day) {
            return Some((Vec3::ZERO, None));
        }
        let Some((id, p, d)) = m.target.and_then(|t| players.iter().find(|p| p.0 == t && !p.3)).map(|p| (p.0, p.1, p.1.distance(m.pos))) else {
            return Some((m.wander * speed * 0.6, None));
        };
        let dir = plat(p - m.pos).normalize_or_zero();
        self.mord(m, id, p, acts);
        if m.on_ground {
            m.am.faune.garde = 0;
            if (3.0..8.0).contains(&d) && m.am.faune.repos <= 0 {
                (m.vel, m.am.faune.garde, m.am.faune.repos) = (dir * 9.0 + Vec3::Y * 8.0, 1, 50);
                self.voix(m, son::BETE_MIAULE);
            }
        } else if m.am.faune.garde > 0 {
            if m.am.faune.garde == 1 && m.vel.y < 0.0 && d > 1.6 {
                (m.vel, m.am.faune.garde) = (dir * 11.0 + Vec3::Y * 8.0, 2);
                acts.push(Act::Send(ServerMsg::Particles { kind: 14, pos: m.pos.to_array(), delta: [0.2, 0.0, 0.2], speed: 0.05, count: 8 }));
            }
            return Some((dir * if m.am.faune.garde == 2 { 11.0 } else { 9.0 }, Some(dir)));
        }
        Some((if d > 1.0 { steer(&self.srv.world, m, p, speed, difficulty, &mut self.rng, paths) } else { Vec3::ZERO }, Some(dir)))
    }

    /// Le Cavalier sans tete : il charge, passe, revient ; un pont couvert l'arrete.
    #[allow(clippy::too_many_arguments)]
    fn cavalier(&mut self, m: &mut Mob, players: &[Joueur], speed: f64, day: bool, difficulty: u8, paths: &mut u32, acts: &mut Vec<Act>) -> Pas {
        if self.partie_au_jour(m, day) {
            return Some((Vec3::ZERO, None));
        }
        let Some((id, p, d)) = self.voyageur(m, players, 64.0) else {
            m.target = None;
            return Some((m.wander * speed * 0.4, None));
        };
        m.target = Some(id);
        let dir = plat(p - m.pos).normalize_or_zero();
        if d < 40.0 && pont_couvert(&self.srv.world, p) {
            // Il s'arrete a vingt pas, se cabre, jette sa tete en feu, et la nuit le reprend.
            m.am.faune.garde += 1;
            (m.am.faune.geste, m.am.faune.reste) = (geste::DRESSE, 6);
            match m.am.faune.garde {
                20 => self.voix(m, son::BETE_GALOP),
                70 => {
                    let d_ou = m.pos + Vec3::Y * 2.6;
                    acts.push(Act::Shoot(d_ou, (p + Vec3::Y - d_ou).normalize_or_zero() * 20.0, 1, m.id));
                }
                90.. => {
                    acts.push(Act::Send(ServerMsg::Particles { kind: 1, pos: (m.pos + Vec3::Y * 1.3).to_array(), delta: [0.7, 1.0, 0.7], speed: 0.02, count: 40 }));
                    let quoi = shared::usa::dits::dit("Le Cavalier ne passe pas le pont. Il n'en reste qu'une odeur de citrouille brûlée.", &[]);
                    self.info(id, &quoi);
                    m.dead = true;
                }
                _ => {}
            }
            let recule = if d < 9.0 { -dir * speed * 0.5 } else { Vec3::ZERO };
            return Some((recule, Some(dir)));
        }
        m.am.faune.garde = 0;
        if (self.srv.tick + m.id as u64).is_multiple_of(60) {
            self.voix(m, son::BETE_GALOP);
        }
        // Apres un coup, il passe tout droit avant de faire demi-tour.
        if let Some((vers, t)) = m.am.faune.but {
            m.am.faune.but = (t > 0).then_some((vers, t - 1));
            return Some((vers * speed, Some(vers)));
        }
        if self.mord(m, id, p, acts) {
            (m.am.faune.coup, m.am.faune.but) = (40, Some((dir, 26)));
            return Some((dir * speed, Some(dir)));
        }
        Some((steer(&self.srv.world, m, p, speed, difficulty, &mut self.rng, paths), Some(dir)))
    }

    /// Le Bigfoot marche et fuit comme une bete ; il laisse une empreinte tous les trois pas.
    fn bigfoot(&mut self, m: &mut Mob) -> Pas {
        let (p, garde) = (m.pos, m.am.faune.but);
        if m.on_ground && garde.is_none_or(|g| plat(g.0 - p).length() > 2.6) {
            m.am.faune.but = Some((p, 0));
            if garde.is_some() {
                let yaw = m.yaw;
                self.plus(move |s| s.empreinte(p, yaw));
            }
        }
        None
    }

    /// L'automate : immobile tant qu'on ne touche a rien ; puis il leve le bras, et l'abat.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn automate(&mut self, m: &mut Mob, players: &[Joueur], frappee: bool, speed: f64, difficulty: u8, paths: &mut u32, acts: &mut Vec<Act>) -> Pas {
        let chez = m.am.faune.but.get_or_insert((m.pos, 0)).0;
        if m.am.faune.proie.is_none() {
            m.target = None;
            let voleur = players.iter().filter(|p| !p.3 && p.1.distance(m.pos) < 14.0).find(|p| {
                let coffre = self.srv.clients.get(&p.0).is_some_and(|c| matches!(c.window, crate::Win::Chest(q) if milieu(q).distance(m.pos) < 10.0));
                coffre || p.1.distance(m.pos) < 2.4 || frappee && m.slayer.is_none_or(|s| s.0 == p.0)
            });
            if let Some(v) = voleur {
                m.am.faune.proie = Some((v.0, 600));
                self.voix(m, son::BETE_AUTOMATE);
            } else {
                let d = plat(chez - m.pos);
                return Some((if d.length() > 1.0 { steer(&self.srv.world, m, chez, speed, difficulty, &mut self.rng, paths) } else { Vec3::ZERO }, None));
            }
        }
        let Some((id, t)) = m.am.faune.proie else { return Some((Vec3::ZERO, None)) };
        let Some(p) = players.iter().find(|p| p.0 == id && !p.3 && t > 0 && p.1.distance(chez) < 26.0).map(|p| p.1) else {
            m.am.faune.proie = None;
            return Some((Vec3::ZERO, None));
        };
        m.am.faune.proie = Some((id, t - 1));
        let dir = plat(p - m.pos).normalize_or_zero();
        let d = p.distance(m.pos);
        match m.am.faune.geste {
            geste::LEVE => {
                if m.am.faune.reste <= 1 {
                    (m.am.faune.geste, m.am.faune.reste, m.am.faune.repos) = (geste::ABAT, 12, 26);
                    self.voix(m, son::BETE_MARTEAU);
                    if d < 2.9 {
                        acts.push(Act::Hurt(id, m.melee(), dir * 11.0 + Vec3::Y * 5.0, m.id));
                    }
                }
                Some((Vec3::ZERO, Some(dir)))
            }
            geste::ABAT => Some((Vec3::ZERO, Some(dir))),
            _ if d < 2.3 && m.am.faune.repos <= 0 => {
                (m.am.faune.geste, m.am.faune.reste) = (geste::LEVE, 14);
                Some((Vec3::ZERO, Some(dir)))
            }
            _ => Some((if d > 1.4 { steer(&self.srv.world, m, p, speed, difficulty, &mut self.rng, paths) } else { Vec3::ZERO }, Some(dir))),
        }
    }

    /// Les trois qui volent : le Diable, le snallygaster, l'homme-papillon.
    pub(super) fn legende_vole(&mut self, m: &mut Mob, players: &[Joueur], day: bool, acts: &mut Vec<Act>) {
        let (hw, h) = m.dims();
        let c = cell(m.pos);
        let sol = self.srv.world.column_find(c[0], c[2], |b, _| b == WATER || blocks::solid(b, 0)).map_or(m.pos.y - 8.0, |y| y as f64 + 1.0);
        let pres = self.voyageur(m, players, 72.0);
        let frappee = m.hp < m.am.faune.vie;
        // Le dragon du Pilate compte lui-meme les coups que ses ecailles arretent.
        if m.skin != shared::suisse::betes::DRAGON_DU_PILATE {
            m.am.faune.vie = m.hp;
        }
        m.panic = 0.0;
        // Le jour les chasse ; l'homme-papillon reste tant que l'orage n'est pas la.
        let fini = match m.skin {
            HOMME_PAPILLON => self.srv.weather.rain && self.srv.weather.thunder || m.am.faune.garde > 3600,
            shared::suisse::betes::DRAGON_DU_PILATE => false,
            shared::suisse::betes::VOUIVRE => day && m.am.faune.phase == 0,
            _ => day,
        };
        let (veut, vif, regarde) = if fini && !m.pet.kept {
            if m.pos.y > sol + 40.0 || self.rng.range(0, 200) == 0 {
                m.dead = true;
                return;
            }
            (Vec3::new(m.yaw.sin() * 5.0, 6.0, m.yaw.cos() * 5.0), 0.1, None)
        } else if m.skin == HOMME_PAPILLON {
            m.am.faune.garde += 1;
            match pres {
                // Il reste a vingt pas, au-dessus, et regarde ; qui s'approche le fait monter.
                Some((_, p, _)) => {
                    let d = plat(p - m.pos);
                    let ecart = d.length() - 18.0;
                    let haut = if d.length() < 9.0 { 14.0 } else { 7.0 } + (self.srv.tick as f64 * 0.05).sin() * 0.6;
                    (d.normalize_or_zero() * ecart.clamp(-5.0, 4.0) + Vec3::Y * ((sol.max(p.y) + haut - m.pos.y) * 0.8).clamp(-3.0, 5.0), 0.1, Some(d))
                }
                None => (Vec3::Y * (sol + 8.0 - m.pos.y).clamp(-1.0, 2.0), 0.1, None),
            }
        } else if m.skin == shared::suisse::betes::DRAGON_DU_PILATE {
            self.dragon(m, players, sol, acts)
        } else if m.skin == shared::suisse::betes::VOUIVRE {
            self.vouivre_vole(m, players, day, sol, acts)
        } else {
            self.rapace_de_nuit(m, pres, sol, frappee, acts)
        };
        m.vel += (veut - m.vel) * vif;
        let r = move_body(&self.srv.world, &mut m.pos, &mut m.vel, hw, h, 0.0, DT);
        if r.hit_wall {
            m.vel.y = m.vel.y.max(5.0);
            m.am.faune.proie = None;
        }
        m.on_ground = false;
        let vers = regarde.unwrap_or(plat(m.vel));
        if vers.length() > 0.25 {
            m.yaw = vers.x.atan2(vers.z);
        }
    }

    /// Le Diable et le snallygaster tournent au-dessus de leur proie, crient, puis plongent.
    pub(super) fn rapace_de_nuit(&mut self, m: &mut Mob, pres: Option<(u32, Vec3, f64)>, sol: f64, frappee: bool, acts: &mut Vec<Act>) -> (Vec3, f64, Option<Vec3>) {
        let diable = m.skin == DIABLE_JERSEY;
        // Son vol fait, le Diable file avec.
        if m.am.faune.vol.is_some() {
            let loin = pres.map_or(plat(m.vel), |p| plat(m.pos - p.1)).normalize_or(Vec3::X);
            if pres.is_none_or(|p| p.2 > 55.0) {
                m.dead = true;
            }
            return (loin * 9.0 + Vec3::Y * (sol + 9.0 - m.pos.y).clamp(-2.0, 4.0), 0.12, None);
        }
        let Some((id, p, d)) = pres else {
            let a = self.srv.tick as f64 * 0.02 + m.id as f64;
            return (Vec3::new(a.sin() * 5.0, (sol + 14.0 - m.pos.y).clamp(-2.0, 2.0), a.cos() * 5.0), 0.1, None);
        };
        if frappee {
            (m.am.faune.proie, m.am.faune.repos) = (None, 60);
        }
        if let Some((_, t)) = m.am.faune.proie {
            let vise = p + Vec3::Y * 1.0 - m.pos;
            m.am.faune.proie = (t > 0).then_some((id, t - 1));
            m.am.faune.geste = geste::PLANE;
            if vise.length() < m.dims().0 + 1.2 {
                let dir = plat(vise).normalize_or_zero();
                acts.push(Act::Hurt(id, m.melee(), dir * 6.0 + Vec3::Y * 3.0, m.id));
                (m.am.faune.proie, m.am.faune.repos) = (None, if diable { 160 } else { 110 });
                if diable {
                    let moi = m.id;
                    self.plus(move |s| {
                        s.diable_vole(moi, id);
                    });
                }
            }
            return (vise.normalize_or_zero() * 14.0, 0.22, None);
        }
        m.am.faune.geste = 0;
        if m.am.faune.repos <= 0 && d < 34.0 && shared::path::sees(&self.srv.world, m.pos + Vec3::Y * 0.5, p + Vec3::Y * 1.62) {
            m.am.faune.proie = Some((id, 70));
            self.voix(m, if diable { son::BETE_CRI } else { son::BETE_BEC });
        }
        // Le cercle, a douze blocs de haut.
        let e = plat(m.pos - p);
        let tour = Vec3::new(e.z, 0.0, -e.x).normalize_or(Vec3::X);
        let rentre = -e.normalize_or_zero() * ((e.length() - 14.0) * 0.4).clamp(-3.0, 6.0);
        ((tour * 6.0 + rentre).clamp_length_max(8.0) + Vec3::Y * (sol.max(p.y) + 12.0 - m.pos.y).clamp(-3.0, 4.0), 0.1, None)
    }
}

impl Server {
    /// Le splintercat a fendu ce tronc : trois buches volent en eclats ; un arbre creux sur trois cachait du miel.
    pub(crate) fn fendre(&mut self, q: [i32; 3]) {
        let mut n = 0;
        for k in 0..3 {
            let p = [q[0], q[1] + k, q[2]];
            if !self.world.get(p).is_some_and(|(b, _)| woods::is_log(b)) {
                break;
            }
            self.world.set(p, AIR, 0);
            n += 1;
        }
        if n == 0 {
            return;
        }
        let la = milieu(q) + Vec3::Y * 0.6;
        self.broadcast(ServerMsg::Particles { kind: 14, pos: la.to_array(), delta: [0.4, 0.6, 0.4], speed: 0.05, count: 20 }, None);
        self.sound(q, son::BETE, son::BETE_FEND);
        let batons = 2 + self.rng.range(0, 4) as u8;
        self.spawn_drop(la, Vec3::Y * 3.0, Stack::new(items::STICK, batons), 0.5);
        if self.rng.range(0, 3) == 0 {
            self.spawn_drop(la, Vec3::Y * 3.0, Stack::new(items::MITSURO, 2), 0.5);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::terre::USA;
    use std::sync::mpsc;

    type Boite = mpsc::Receiver<ServerMsg>;

    /// Une prairie des USA en altitude, la nuit ; `bassin` : tant de blocs d'eau sous la surface.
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
            for y in 301 - bassin..=314 {
                srv.world.set([x, y, z], if y <= 300 { WATER } else { AIR }, 0);
            }
        }
        srv.world.updates.clear();
        srv.rules.difficulty = shared::rules::NORMAL;
        srv.time = 0.75;
        (srv, Vec3::new(0.5, 301.0, 0.5))
    }

    fn joueur(srv: &mut Server, pos: Vec3, tient: Option<items::Id>) -> Boite {
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, pos.to_array());
        (c.ready, c.dim, c.sel, c.on_ground) = (true, srv.dim, 0, true);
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

    fn vit(srv: &Server, id: u32) -> bool {
        srv.mobs.iter().any(|m| m.id == id)
    }

    fn avance(srv: &mut Server, n: u32) {
        for _ in 0..n {
            srv.tick += 1;
            srv.tick_mobs();
        }
    }

    /// Un arbre : cinq troncs et leur feuillage sauvage.
    fn arbre_la(srv: &mut Server, x: i32, z: i32) {
        let log = woods::log(woods::CHENE_BLANC);
        for y in 301..306 {
            srv.world.set([x, y, z], log, 0);
        }
        for (dx, dz) in (-1..=1).flat_map(|a| (-1..=1).map(move |b| (a, b))) {
            srv.world.set([x + dx, 306, z + dz], woods::leaves(woods::CHENE_BLANC), woods::LEAF_WILD);
        }
        srv.world.updates.clear();
    }

    /// Le jackalope repete ce qu'on dit pres de lui, deux secondes apres.
    #[test]
    fn le_jackalope_repete() {
        let (mut srv, o) = prairie(0);
        let rx = joueur(&mut srv, o, None);
        nait(&mut srv, JACKALOPE, o + Vec3::X * 12.0);
        srv.chat(1, "bonjour la plaine".into());
        srv.tick_legendes();
        let echo = |rx: &Boite| rx.try_iter().any(|m| matches!(m, ServerMsg::Chat { text, .. } if text.contains("petite voix") && text.contains("bonjour la plaine")));
        assert!(!echo(&rx));
        srv.tick += 46;
        srv.tick_legendes();
        assert!(echo(&rx));
    }

    /// Le squonk frappe fond en larmes ; attrape aussi.
    #[test]
    fn le_squonk_fond_en_larmes() {
        for lasso in [false, true] {
            let (mut srv, o) = prairie(0);
            let _rx = joueur(&mut srv, o, None);
            let id = nait(&mut srv, SQUONK, o + Vec3::X * 3.0);
            avance(&mut srv, 2);
            if lasso {
                mob(&mut srv, id).leash.to = Some(shared::proto::Tether::Player(1));
            } else {
                mob(&mut srv, id).hp -= 1.0;
            }
            avance(&mut srv, 60);
            assert!(!vit(&srv, id), "il a fondu (lasso {lasso})");
            assert_eq!(srv.drops.iter().filter(|d| d.stack.id == shared::apport::LARMES_SQUONK).count(), 1);
        }
    }

    /// Le hidebehind regarde passe derriere un tronc ; dans le dos, il approche et frappe.
    #[test]
    fn le_hidebehind_ne_se_montre_pas() {
        let (mut srv, o) = prairie(0);
        let _rx = joueur(&mut srv, o, None);
        arbre_la(&mut srv, 6, 10);
        let id = nait(&mut srv, HIDEBEHIND, o + Vec3::Z * 10.0);
        // On regarde vers +z.
        srv.clients.get_mut(&1).unwrap().yaw = 0.0;
        avance(&mut srv, 3);
        let p = mob(&mut srv, id).pos;
        assert!(p.distance(milieu([6, 301, 10])) < 2.0, "derriere l'arbre : {p:?}");
        // Le dos tourne : il vient frapper.
        srv.clients.get_mut(&1).unwrap().yaw = std::f64::consts::PI;
        let hp = srv.clients[&1].hp;
        avance(&mut srv, 200);
        assert!(srv.clients[&1].hp < hp);
    }

    /// Le splintercat fend un arbre sauvage, jamais un poteau pose.
    #[test]
    fn le_splintercat_fend_les_arbres() {
        let (mut srv, o) = prairie(0);
        let _rx = joueur(&mut srv, o - Vec3::X * 20.0, None);
        for y in 301..305 {
            srv.world.set([-4, y, 0], woods::log(woods::CHENE_BLANC), 0);
        }
        arbre_la(&mut srv, 5, 0);
        nait(&mut srv, SPLINTERCAT, o);
        avance(&mut srv, 260);
        assert_eq!(srv.world.get([5, 301, 0]).map(|b| b.0), Some(AIR), "l'arbre est fendu");
        assert_ne!(srv.world.get([-4, 301, 0]).map(|b| b.0), Some(AIR), "le poteau tient");
        assert!(srv.drops.iter().any(|d| d.stack.id == items::STICK));
    }

    /// Le chat-cactus boit, puis danse.
    #[test]
    fn le_chat_cactus_danse() {
        let (mut srv, o) = prairie(0);
        let _rx = joueur(&mut srv, o - Vec3::X * 20.0, None);
        srv.world.set([5, 301, 0], blocks::CACTUS, 0);
        let id = nait(&mut srv, CHAT_CACTUS, o);
        let mut vus = std::collections::HashSet::new();
        for _ in 0..400 {
            avance(&mut srv, 1);
            vus.insert(mob(&mut srv, id).am.faune.geste);
        }
        assert!(vus.contains(&geste::DRESSE) && vus.contains(&geste::DANSE), "{vus:?}");
    }

    /// Le hugag dort contre un arbre ; on le coupe, il tombe.
    #[test]
    fn le_hugag_s_adosse_et_tombe() {
        let (mut srv, o) = prairie(0);
        let _rx = joueur(&mut srv, o - Vec3::X * 20.0, None);
        arbre_la(&mut srv, 6, 0);
        let id = nait(&mut srv, HUGAG, o);
        avance(&mut srv, 300);
        assert_eq!(mob(&mut srv, id).am.faune.geste, geste::ADOSSE);
        for y in 301..306 {
            srv.world.set([6, y, 0], AIR, 0);
        }
        avance(&mut srv, 3);
        assert_eq!(mob(&mut srv, id).am.faune.geste, geste::COUCHE);
    }

    /// Le wampus bondit deux fois sans toucher terre.
    #[test]
    fn le_wampus_bondit_deux_fois() {
        let (mut srv, o) = prairie(0);
        let _rx = joueur(&mut srv, o, None);
        let id = nait(&mut srv, WAMPUS, o + Vec3::X * 14.0);
        let mut deux = false;
        let hp = srv.clients[&1].hp;
        for _ in 0..300 {
            avance(&mut srv, 1);
            let m = mob(&mut srv, id);
            m.target = Some(1);
            deux |= m.am.faune.garde == 2;
        }
        assert!(deux && srv.clients[&1].hp < hp);
    }

    /// Le Cavalier charge en terrain nu ; devant un pont couvert il s'arrete, jette sa tete et disparait.
    #[test]
    fn le_cavalier_ne_passe_pas_le_pont_couvert() {
        let (mut srv, o) = prairie(0);
        let _rx = joueur(&mut srv, o, None);
        nait(&mut srv, CAVALIER, o + Vec3::X * 20.0);
        let hp = srv.clients[&1].hp;
        avance(&mut srv, 120);
        assert!(srv.clients[&1].hp < hp, "il charge");
        srv.mobs.clear();
        srv.clients.get_mut(&1).unwrap().hp = 20.0;
        for (x, z) in (-2..=2).flat_map(|a| (-2..=2).map(move |b| (a, b))) {
            srv.world.set([x, 297, z], WATER, 0);
            srv.world.set([x, 305, z], woods::planks(woods::CHENE_BLANC), 0);
        }
        assert!(pont_couvert(&srv.world, o));
        let id = nait(&mut srv, CAVALIER, o + Vec3::X * 20.0);
        let mut tete = false;
        for _ in 0..140 {
            avance(&mut srv, 1);
            tete |= !srv.projs.is_empty();
        }
        assert!(tete && !vit(&srv, id));
    }

    /// Le Diable crie, plonge, vole un plat, et le rend si on l'abat.
    #[test]
    fn le_diable_vole_un_plat() {
        let (mut srv, o) = prairie(0);
        let _rx = joueur(&mut srv, o, Some(items::BREAD));
        let id = nait(&mut srv, DIABLE_JERSEY, o + Vec3::new(10.0, 10.0, 0.0));
        for _ in 0..600 {
            avance(&mut srv, 1);
            if mob(&mut srv, id).am.faune.vol.is_some() {
                break;
            }
        }
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(15));
        mob(&mut srv, id).hp = 0.0;
        avance(&mut srv, 1);
        assert!(srv.drops.iter().any(|d| d.stack.id == items::BREAD));
    }

    /// Le Bigfoot laisse des empreintes, et le temps les efface.
    #[test]
    fn le_bigfoot_laisse_ses_pas() {
        let (mut srv, o) = prairie(0);
        let _rx = joueur(&mut srv, o, None);
        nait(&mut srv, BIGFOOT, o + Vec3::X * 8.0);
        avance(&mut srv, 120);
        let pas: Vec<[i32; 3]> = (-40..=40).flat_map(|x| (-40..=40).map(move |z| [x, 301, z])).filter(|q| srv.world.get(*q).is_some_and(|b| b.0 == shared::apport::EMPREINTE)).collect();
        assert!(pas.len() >= 2, "{}", pas.len());
        for _ in 0..60 {
            srv.random_tick(pas[0]);
        }
        assert_eq!(srv.world.get(pas[0]).map(|b| b.0), Some(AIR));
    }

    /// L'automate ne bouge pas tant qu'on garde ses distances ; qui ouvre le coffre le reveille.
    #[test]
    fn l_automate_garde_le_coffre() {
        let (mut srv, o) = prairie(0);
        let _rx = joueur(&mut srv, o + Vec3::X * 6.0, None);
        let id = nait(&mut srv, AUTOMATE, o);
        avance(&mut srv, 80);
        assert!(mob(&mut srv, id).pos.distance(o) < 0.3);
        srv.world.set([7, 301, 0], blocks::CHEST, 0);
        srv.clients.get_mut(&1).unwrap().window = crate::Win::Chest([7, 301, 0]);
        let hp = srv.clients[&1].hp;
        avance(&mut srv, 160);
        assert!(srv.clients[&1].hp < hp);
    }

    /// L'homme-papillon parait la veille d'un orage, une fois, et ne frappe personne.
    #[test]
    fn l_homme_papillon_annonce_l_orage() {
        let w = |rain, thunder, rain_t, thunder_t| crate::meteo::Weather { rain, thunder, rain_t, thunder_t, clear_t: 0 };
        assert!(veille_d_orage(&w(false, false, 3000, 5000)));
        assert!(veille_d_orage(&w(true, false, 9000, 2000)));
        assert!(!veille_d_orage(&w(false, false, 30_000, 5000)));
        assert!(!veille_d_orage(&w(true, false, 1000, 2000)), "la pluie finit avant");
        assert!(!veille_d_orage(&w(true, true, 1000, 2000)), "il est la");
        let (mut srv, o) = prairie(0);
        let _rx = joueur(&mut srv, o, None);
        let hp = srv.clients[&1].hp;
        let id = nait(&mut srv, HOMME_PAPILLON, o + Vec3::new(20.0, 7.0, 0.0));
        avance(&mut srv, 400);
        assert!(srv.clients[&1].hp == hp && mob(&mut srv, id).pos.distance(o) > 9.0);
    }

    /// Le Marteau frappe, fonce, et se trouve a bout de souffle ; abattu, il laisse la legende, une fois par joueur.
    #[test]
    fn le_marteau_a_vapeur_et_sa_legende() {
        let (mut srv, o) = prairie(0);
        let rx = joueur(&mut srv, o, None);
        let id = nait(&mut srv, MARTEAU_VAPEUR, o + Vec3::X * 12.0);
        let mut phases = std::collections::HashSet::new();
        let hp = srv.clients[&1].hp;
        for _ in 0..900 {
            avance(&mut srv, 1);
            srv.clients.get_mut(&1).unwrap().hp = srv.clients[&1].hp.max(8.0);
            phases.insert(mob(&mut srv, id).am.faune.phase);
        }
        assert!(srv.clients[&1].hp < hp && phases.contains(&boss_usa::A_BOUT) && phases.contains(&boss_usa::FRAPPE), "{phases:?}");
        // Sa cuirasse arrete deux tiers d'un coup quand il n'est pas a bout.
        mob(&mut srv, id).am.faune.phase = boss_usa::CHERCHE;
        avance(&mut srv, 1);
        let avant = mob(&mut srv, id).hp;
        (mob(&mut srv, id).hp, mob(&mut srv, id).am.faune.phase) = (avant - 20.0, boss_usa::CHERCHE);
        avance(&mut srv, 1);
        assert!((avant - mob(&mut srv, id).hp - 7.0).abs() < 0.01);
        srv.tick = srv.tick / 10 * 10;
        srv.tick_du_pays();
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Boss { hp: Some(_), kind: MARTEAU_VAPEUR })));
        srv.boss_vaincu(MARTEAU_VAPEUR, o);
        srv.boss_vaincu(MARTEAU_VAPEUR, o);
        let n = srv.clients[&1].inv.iter().flatten().filter(|s| s.id == shared::apport::MARTEAU_HENRY).count();
        assert_eq!((n, srv.vie.tunnels.len()), (1, 1));
    }

    /// On entre dans la salle du tunnel : la machine se reveille, une seule ; vaincue, elle dort huit jours.
    #[test]
    fn la_machine_se_reveille_dans_sa_salle() {
        use shared::usa::donjons;
        let mut srv = Server::new(2026, None);
        srv.dim = USA;
        srv.world.dim = USA;
        srv.rules.difficulty = shared::rules::NORMAL;
        let seed = srv.world.graine();
        let s = donjons::chercher(seed, "tunnel_de_john_henry", 0, 0, 30_000).expect("un tunnel");
        let s = donjons::salle_du_marteau(seed, s[0], s[2]).unwrap();
        for (dx, dz) in (-2..=2).flat_map(|a| (-2..=2).map(move |b| (a, b))) {
            srv.world.ensure((s[0].div_euclid(16) + dx, s[2].div_euclid(16) + dz));
        }
        let _rx = joueur(&mut srv, milieu(s) + Vec3::X * 6.0, None);
        let compte = |srv: &Server| srv.mobs.iter().filter(|m| m.skin == MARTEAU_VAPEUR).count();
        srv.reveiller_la_machine();
        srv.reveiller_la_machine();
        assert_eq!(compte(&srv), 1);
        srv.mobs.clear();
        srv.boss_vaincu(MARTEAU_VAPEUR, milieu(s));
        srv.reveiller_la_machine();
        assert_eq!(compte(&srv), 0);
        srv.day += 9;
        srv.reveiller_la_machine();
        assert_eq!(compte(&srv), 1);
    }

    /// La Baleine blanche saute sous le nageur, retombe a bout de souffle, et n'attaque que qui est en mer.
    #[test]
    fn la_baleine_blanche_saute() {
        let (mut srv, o) = prairie(20);
        let _rx = joueur(&mut srv, o, None);
        assert!(srv.appeler_la_baleine(o), "l'eau est assez profonde");
        let id = srv.mobs.last().unwrap().id;
        let mut phases = std::collections::HashSet::new();
        let hp = srv.clients[&1].hp;
        for _ in 0..2400 {
            avance(&mut srv, 1);
            let c = srv.clients.get_mut(&1).unwrap();
            (c.pos, c.hp) = (o.to_array(), c.hp.max(6.0));
            phases.insert(mob(&mut srv, id).am.faune.phase);
        }
        assert!(phases.contains(&boss_usa::SAUTE) && phases.contains(&boss_usa::A_BOUT), "{phases:?}");
        assert!(srv.clients[&1].hp < hp);
        let (sec, o) = prairie(0);
        let mut sec = sec;
        assert!(!sec.appeler_la_baleine(o));
    }
}
