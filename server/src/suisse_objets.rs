//! Les objets d'or de la Suisse (lot M13 de son plan), ceux qu'elle fait avec le Japon et les USA (M15), et ce que les
//! premiers attendaient encore (M14).
//!
//! Un objet de legende ne se gagne qu'une fois par personne (`donner_legende`). Ce qu'il fait de plus fort ne sert
//! qu'une fois par jour, ou par semaine : `vie.usages` s'en souvient, et le serveur peut s'arreter entre-temps.
//!
//! Le poste des trois mondes n'a qu'une regle : un colis est toujours quelque part, et a un seul endroit. Le plateau de
//! chacun, les colis en route et les adresses sont dans le meme fichier, ecrit d'un coup.
use super::*;
use glam::DVec3 as Vec3;
use shared::apport as ap;
use shared::blocks::{AIR, B, ICE, WATER};
use shared::cables::{self, Portee};
use shared::effects::{self as fx, Effect};
use shared::mobs as mk;
use shared::proto::{chat::INFO, sound as son};
use shared::suisse::horlogerie as hl;
use shared::terre::Terre;
use shared::usa::dits::dit;

/// Le plateau du poste.
const PLATEAU: usize = 9;
/// Une grande cabine : blocs par tick au plus fort, son arret a chaque bout, l'ecart qu'elle prend pour passer un pylone.
const ALLURE: f64 = 0.24;
const ARRET: f64 = 160.0;
const ECART: f64 = 1.9;
/// Une boite a secret : combien de gestes, et combien de ticks entre deux.
const GESTES: usize = 4;
const HESITE: u64 = 100;
/// Jusqu'ou porte un pont suspendu.
const PONT: i32 = 48;
/// Le carreau de Tell : sa portee, son coup.
const CARREAU: f64 = 56.0;
const COUP: f64 = 40.0;
/// L'accordeon a sa voix parmi celles du tambour.
const ACCORDEON_VOIX: u8 = 6;

/// Les huit bienfaits du banquet, un par convive.
const BIENFAITS: [u8; 8] = [fx::SPEED, fx::STRENGTH, fx::REGENERATION, fx::RESISTANCE, fx::LUCK, fx::NIGHT_VISION, fx::WATER_BREATHING, fx::HASTE];

/// Ce que les objets retiennent le temps d'une partie.
#[derive(Default)]
pub(crate) struct Liens {
    /// Les gestes en cours sur une boite : laquelle, quand, lesquels.
    boites: HashMap<u32, ([i32; 3], u64, Vec<u8>)>,
    /// Qui a deja mange a ce banquet.
    convives: HashMap<(Terre, [i32; 3]), HashSet<u32>>,
    /// Les etages d'un bouquet encore a tirer.
    feux: Vec<(u64, Terre, Vec3, &'static [u8])>,
    /// Le pylone ou l'on a accroche une grande cabine.
    pylones: HashMap<u32, (Terre, [i32; 3])>,
    cabines: HashMap<u32, Portee>,
    /// Ceux que gele le coeur du glacier (voir `donjons_suisses`).
    pub(crate) geles: HashSet<u32>,
}

fn milieu(q: [i32; 3]) -> Vec3 {
    Vec3::new(q[0] as f64 + 0.5, q[1] as f64, q[2] as f64 + 0.5)
}

fn case(p: Vec3) -> [i32; 3] {
    [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32]
}

fn regard(c: &Client) -> Vec3 {
    Vec3::new(c.yaw.sin() * c.pitch.cos(), c.pitch.sin(), c.yaw.cos() * c.pitch.cos())
}

/// La face d'un bloc par ou entre un regard : +x, -x, +y, -y, +z, -z.
fn face_visee(oeil: Vec3, vers: Vec3, bloc: [i32; 3]) -> u8 {
    let (mut face, mut entre) = (2u8, f64::MIN);
    for k in 0..3 {
        if vers[k].abs() < 1e-9 {
            continue;
        }
        let bord = bloc[k] as f64 + (vers[k] < 0.0) as i32 as f64;
        let t = (bord - oeil[k]) / vers[k];
        if t > entre {
            (entre, face) = (t, k as u8 * 2 + (vers[k] > 0.0) as u8);
        }
    }
    face
}

impl Server {
    fn prendre_un(&mut self, id: u32) {
        if let Some(c) = self.clients.get_mut(&id).filter(|c| c.mode != shared::rules::CREATIVE) {
            c.inv[c.sel] = c.inv[c.sel].and_then(|s| (s.n > 1).then_some(Stack { n: s.n - 1, ..s }));
            c.inv_dirty = true;
        }
    }

    /// Sert un pouvoir qui se repose `jours` jours. Faux, et le joueur le sait, s'il se repose encore.
    fn une_fois(&mut self, id: u32, mot: &str, jours: u64) -> bool {
        let Some(qui) = self.compte_de(id) else { return false };
        let cle = format!("{qui} {mot}");
        let reste = self.vie.usages.get(&cle).map_or(0, |j| (j + jours).saturating_sub(self.day));
        if reste > 0 {
            self.info(id, &dit("Il se repose encore : {} jour(s).", &[&reste.to_string()]));
            return false;
        }
        self.vie.usages.insert(cle, self.day);
        true
    }

    // ------------------------------------------------------------------ le clic d'un objet tenu

    /// Le clic droit d'un objet d'ici. Vrai s'il a servi.
    pub(crate) fn geste_des_liens(&mut self, id: u32, held: items::Id, target: Option<([i32; 3], [i32; 3])>, pret: bool) -> bool {
        const TIENNENT: [items::Id; 9] = [ap::ARBALETE_TELL, ap::PIERRE_DRAGON, ap::CORNE_ROLLIBOCK, ap::CLEF_HORLOGER, ap::SERVANTE_THE, ap::GRANDE_CABINE, ap::PONT_SUSPENDU, ap::ACCORDEON, ap::BOUQUET_FINAL];
        if !TIENNENT.contains(&held) {
            return false;
        }
        let vise = target.filter(|t| self.in_reach(id, t.0));
        // Devant une porte ou un coffre, la clef et la servante laissent le bloc s'ouvrir.
        if held == ap::CLEF_HORLOGER && vise.is_some_and(|t| self.world.get(t.0).is_some_and(|b| ap::neuf(b.0).is_some())) {
            return false;
        }
        if !pret {
            return true;
        }
        match held {
            ap::ARBALETE_TELL => {
                self.repos(id, 20);
                self.carreau_de_tell(id);
            }
            ap::PIERRE_DRAGON => {
                self.repos(id, 20);
                self.pierre_du_dragon(id);
            }
            ap::CORNE_ROLLIBOCK => {
                self.repos(id, 12);
                self.corne(id);
            }
            ap::CLEF_HORLOGER => {
                self.repos(id, 20);
                self.clef(id);
            }
            ap::SERVANTE_THE => {
                self.repos(id, 10);
                let Some((_, la)) = vise else { return true };
                if !self.may_build(id, la) || !self.fits(shared::suisse::betes::SERVANTE, milieu(la)) {
                    return true;
                }
                let yaw = self.clients.get(&id).map_or(0.0, |c| c.yaw + std::f64::consts::PI);
                self.spawn_mob(shared::suisse::betes::SERVANTE, milieu(la), yaw, mk::max_hp(shared::suisse::betes::SERVANTE));
                if let Some(m) = self.mobs.last_mut() {
                    (m.pet.kept, m.am.faune.chez) = (true, Some(milieu(la)));
                }
                self.prendre_un(id);
                self.sound(la, son::LEVER, 0);
                self.info(id, &dit("Posez-lui une tasse ou un plat dans les mains : elle le portera à quelqu'un d'autre.", &[]));
            }
            ap::GRANDE_CABINE => {
                self.repos(id, 6);
                let Some((p, _)) = vise.filter(|t| self.world.get(t.0).is_some_and(|b| b.0 == ap::PYLONE)) else {
                    self.info(id, &dit("Une grande cabine s'accroche à deux têtes de pylône, à 160 blocs au plus l'une de l'autre.", &[]));
                    return true;
                };
                self.accrocher_la_cabine(id, p);
            }
            ap::PONT_SUSPENDU => {
                self.repos(id, 20);
                self.derouler_le_pont(id);
            }
            ap::ACCORDEON => {
                self.repos(id, 20);
                self.accordeon(id);
            }
            _ => {
                self.repos(id, 20);
                self.bouquet(id);
            }
        }
        true
    }

    // ------------------------------------------------------------------ les objets de legende (M13)

    /// Un carreau par jour, qui ne manque pas.
    fn carreau_de_tell(&mut self, id: u32) {
        let Some((oeil, vers)) = self.clients.get(&id).map(|c| (c.eye(), regard(c))) else { return };
        let but = self
            .mobs
            .iter()
            .filter(|m| m.hp > 0.0 && !m.dead && !mk::vehicle(m.kind) && !mk::spectral(m.kind))
            .filter_map(|m| {
                let c = m.pos + Vec3::Y * m.dims().1 * 0.6;
                let d = c - oeil;
                (d.length() < CARREAU && d.normalize_or_zero().dot(vers) > 0.94 && shared::path::sees(&self.world, oeil, c)).then(|| (m.id, c, d.normalize_or_zero().dot(vers)))
            })
            .max_by(|a, b| a.2.total_cmp(&b.2));
        let Some((mob, la, _)) = but else {
            return self.info(id, &dit("L'arbalète attend. Visez quelqu'un : elle ne tire qu'un carreau par jour, et il ne manque pas.", &[]));
        };
        if !self.une_fois(id, "arbalete_de_tell", 1) {
            return;
        }
        let n = (oeil.distance(la) * 1.5) as i32;
        for k in 1..n {
            self.broadcast(ServerMsg::Particles { kind: 34, pos: (oeil + (la - oeil) * (k as f64 / n as f64)).to_array(), delta: [0.0; 3], speed: 0.0, count: 1 }, None);
        }
        self.sound(case(oeil), son::BETE, son::BETE_FEND);
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob) {
            (m.hurt_cd, m.slayer) = (0.0, Some((id, 0)));
        }
        self.nio_smash(mob, COUP, (la - oeil).normalize_or_zero() * 9.0 + Vec3::Y * 3.0, 0);
        self.info(id, &dit("Le carreau est parti droit. Le prochain, demain.", &[]));
    }

    /// Une fois par jour, elle guerit tout.
    fn pierre_du_dragon(&mut self, id: u32) {
        let Some(c) = self.clients.get(&id) else { return };
        let mal: Vec<u8> = c.effects.list.iter().map(|e| e.kind).filter(|k| fx::harmful(*k)).collect();
        if c.hp >= c.max_hp() && mal.is_empty() && c.frozen == 0 && c.fire == 0 {
            return self.info(id, &dit("La pierre est tiède. Vous n'avez rien à guérir.", &[]));
        }
        if !self.une_fois(id, "pierre_du_dragon", 1) {
            return;
        }
        for k in mal {
            self.clear_effects(id, Some(k));
        }
        let p = self.clients.get_mut(&id).map(|c| {
            (c.hp, c.frozen, c.fire, c.stats_dirty) = (c.max_hp(), 0, 0, true);
            Vec3::from(c.pos)
        });
        if let Some(p) = p {
            self.broadcast(ServerMsg::Particles { kind: 17, pos: (p + Vec3::Y).to_array(), delta: [0.5, 0.8, 0.5], speed: 0.05, count: 30 }, None);
            self.sound(case(p), son::BONSHO, 0);
        }
        self.info(id, &dit("La pierre du dragon s'éteint dans votre main. Vous n'avez plus mal nulle part.", &[]));
    }

    /// La premiere eau ou la premiere glace que l'on regarde, a six blocs.
    fn eau_visee(&self, id: u32) -> Option<([i32; 3], B)> {
        let c = self.clients.get(&id)?;
        let (oeil, vers) = (c.eye(), regard(c));
        for k in 1..60 {
            let q = case(oeil + vers * (k as f64 * 0.1));
            let (b, m) = self.world.get(q)?;
            if matches!(b, WATER | ICE) {
                return Some((q, b));
            }
            if blocks::solid(b, m) {
                return None;
            }
        }
        None
    }

    /// La corne gele l'eau ; sur la glace, elle la brise.
    fn corne(&mut self, id: u32) {
        let Some((o, b)) = self.eau_visee(id) else {
            return self.info(id, &dit("La corne ne parle qu'à l'eau et à la glace.", &[]));
        };
        let mut n = 0;
        for (x, z) in (-3..=3i32).flat_map(|x| (-3..=3i32).map(move |z| (x, z))).filter(|(x, z)| x * x + z * z <= 10) {
            let q = [o[0] + x, o[1], o[2] + z];
            let libre = self.world.get([q[0], q[1] + 1, q[2]]).is_some_and(|(b, m)| b != WATER && !blocks::solid(b, m));
            if self.world.get(q).is_none_or(|x| x.0 != b || b == WATER && !shared::liquide::pleine(x)) || !self.may_build(id, q) || b == WATER && !libre {
                continue;
            }
            if b == WATER {
                self.world.set(q, ICE, 0);
            } else {
                self.world.set(q, WATER, 0);
            }
            n += 1;
        }
        if n > 0 {
            self.sound(o, son::BETE, if b == WATER { son::BETE_SOUFFLE } else { son::BETE_FEND });
            self.broadcast(ServerMsg::Particles { kind: 74, pos: (milieu(o) + Vec3::Y).to_array(), delta: [2.0, 0.3, 2.0], speed: 0.05, count: 40 }, None);
        }
    }

    /// La clef remonte un objet use : celui de l'autre main, sinon le plus use de la barre.
    fn clef(&mut self, id: u32) {
        let Some(c) = self.clients.get(&id) else { return };
        let use_de = |s: &Slot| s.map(|s| items::max_dur(s.id)).filter(|p| *p > 0).zip(*s).and_then(|(p, s)| (s.dur < p).then(|| s.dur as f64 / p as f64));
        let ou = if use_de(&c.offhand).is_some() { Some(None) } else { (0..9).filter_map(|k| Some((k, use_de(&c.inv[k])?))).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| Some(x.0)) };
        let Some(ou) = ou else {
            return self.info(id, &dit("La clef ne trouve rien à remonter : mettez l'objet usé dans l'autre main.", &[]));
        };
        if !self.une_fois(id, "clef_de_l_horloger", 8) {
            return;
        }
        let mut quoi = 0;
        if let Some(c) = self.clients.get_mut(&id) {
            let s = match ou {
                Some(k) => &mut c.inv[k],
                None => &mut c.offhand,
            };
            if let Some(st) = s {
                st.dur = items::max_dur(st.id);
                quoi = st.id;
            }
            c.inv_dirty = true;
        }
        let p = self.clients.get(&id).map_or([0; 3], |c| case(Vec3::from(c.pos)));
        self.sound(p, son::LEVER, 0);
        self.info(id, &dit("Trois tours de clef : {} est comme neuf.", &[&items::name(quoi)]));
    }

    // ------------------------------------------------------------------ les meubles

    /// Un clic droit sur un bloc fait a deux ou trois pays.
    pub(crate) fn lien_use(&mut self, id: u32, pos: [i32; 3], b: B) -> bool {
        let Some((_, m)) = self.world.get(pos).filter(|x| x.0 == b) else { return false };
        let etat = m >> 2 & 15;
        match b {
            ap::PARAVENT => {
                self.world.set(pos, b, m & 3 | (etat + 1 & 15) << 2);
                self.sound(pos, son::ZABUTON, 0);
            }
            ap::PLANETAIRE => self.lire_le_planetaire(id, pos),
            ap::POSTE_MONDES => self.au_poste_des_mondes(id, pos),
            ap::VITRAIL_HEURES => {
                let k = ((m >> 5 & 3) + 1) % 3;
                self.world.set(pos, b, m & 0b1_1111 | k << 5);
                self.teinter(pos);
                if let Some(t) = pays_du_vitrail(k) {
                    self.info(id, &dit("Le vitrail suit l'heure de ce pays : {}", &[&shared::terre::nom(t)]));
                }
            }
            ap::BANQUET => return self.au_banquet(id, pos, etat),
            ap::GRANDE_HORLOGE => return self.remonter_la_grande_horloge(id, pos),
            ap::TABLIER if self.clients.get(&id).is_some_and(|c| c.sneaking && c.held().is_none()) => return self.enrouler_le_pont(id, pos),
            _ => return false,
        }
        true
    }

    /// L'heure, la lune et le temps de chaque pays.
    fn lire_le_planetaire(&mut self, id: u32, pos: [i32; 3]) {
        let ici = self.dim;
        for t in shared::terre::toutes() {
            let Some(n) = shared::terre::nation(t) else { continue };
            let (temps, jour) = self.heure_en(t, ici);
            let (h, mn) = hl::heure(temps);
            let ciel = shared::terre::ciel(t);
            let w = if ciel == shared::terre::ciel(ici) { Some(&self.weather) } else { self.ciels.get(&ciel) };
            let quel = match w {
                Some(w) if w.rain && w.thunder => "orage",
                Some(w) if w.rain => "pluie",
                _ => "beau temps",
            };
            self.tell(id, &dit("{} — {} — {} — {}", &[n.nom, &hl::dire(h, mn), &hl::dire_la_lune(hl::jours_avant_la_lune(jour, temps)), &dit(quel, &[])]), INFO);
        }
        self.sound(pos, son::LEVER, 0);
    }

    /// Une place au banquet : huit parts, chacune avec son bienfait ; on ne se sert qu'une fois.
    fn au_banquet(&mut self, id: u32, pos: [i32; 3], etat: u8) -> bool {
        let cle = (self.dim, pos);
        if self.liens.convives.get(&cle).is_some_and(|c| c.contains(&id)) {
            self.info(id, &dit("Vous avez eu votre part : les autres sont pour les autres.", &[]));
            return true;
        }
        self.liens.convives.entry(cle).or_default().insert(id);
        if let Some(c) = self.clients.get_mut(&id) {
            c.hunger = (c.hunger + 10.0).min(20.0);
            c.saturation = (c.saturation + 10.0).min(c.hunger);
            c.stats_dirty = true;
        }
        self.give_effect(id, Effect::new(BIENFAITS[(etat & 7) as usize], 0, 6000));
        self.act(id, shared::proto::act::SWING);
        let Some((b, m)) = self.world.get(pos) else { return true };
        if etat >= 7 {
            self.world.set(pos, AIR, 0);
            self.liens.convives.remove(&cle);
        } else {
            self.world.set(pos, b, m & 3 | (etat + 1) << 2);
        }
        true
    }

    fn teinter(&mut self, pos: [i32; 3]) {
        let Some((b, m)) = self.world.get(pos).filter(|b| b.0 == ap::VITRAIL_HEURES) else { return };
        let Some(t) = pays_du_vitrail(m >> 5 & 3) else { return };
        let k = (self.heure_en(t, self.dim).0.fract() * 8.0) as u8 & 7;
        if m >> 2 & 7 != k {
            self.world.set(pos, b, m & 0b110_0011 | k << 2);
        }
    }

    // ------------------------------------------------------------------ la boite a secret (M14)

    /// Un geste sur une boite a secret : la face touchee, debout ou accroupi. Les quatre premiers sont le secret ; les
    /// memes, dans l'ordre, l'ouvrent.
    pub(crate) fn boite_use(&mut self, id: u32, pos: [i32; 3]) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let geste = face_visee(c.eye(), regard(c), pos) + if c.sneaking { 8 } else { 0 };
        let tick = self.tick;
        let e = self.liens.boites.entry(id).or_insert_with(|| (pos, tick, Vec::new()));
        if e.0 != pos || tick > e.1 + HESITE {
            *e = (pos, tick, Vec::new());
        }
        e.1 = tick;
        e.2.push(geste);
        let faits = e.2.clone();
        let paire = self.world.art(pos);
        let secret = self.vie.secrets.get(&paire).cloned();
        self.sound(pos, son::BUTTON, 0);
        if faits.len() < GESTES {
            if secret.is_none() {
                self.info(id, &dit("La boîte retient ce geste : {} sur 4.", &[&faits.len().to_string()]));
            }
            return true;
        }
        self.liens.boites.remove(&id);
        let paire = match secret {
            Some(s) if s == faits => paire,
            Some(_) => {
                self.info(id, &dit("Rien ne bouge. Ce n'était pas la bonne suite.", &[]));
                return true;
            }
            None => {
                let p = if paire == 0 { self.nouvelle_paire() } else { paire };
                self.world.set_art(pos, p);
                self.vie.secrets.insert(p, faits);
                self.info(id, &dit("Un déclic. Elle ne s'ouvrira plus qu'à ces quatre gestes-là.", &[]));
                p
            }
        };
        self.ouvrir_la_paire(id, pos, paire, croisees::MALLE);
        true
    }

    // ------------------------------------------------------------------ le poste des trois mondes

    /// Le plateau de ce joueur, le meme a tous les postes de tous les mondes.
    fn au_poste_des_mondes(&mut self, id: u32, pos: [i32; 3]) {
        let Some(qui) = self.compte_de(id) else { return };
        let (nom, tient, bas) = self.clients.get(&id).map_or((String::new(), None, false), |c| (c.name.clone(), c.held(), c.sneaking));
        self.vie.adresses.insert(qui.clone(), nom);
        if bas {
            return self.adresser(id, &qui);
        }
        if tient.is_some_and(|t| shared::terre::NATIONS.iter().any(|n| n.monnaie == t)) {
            return self.poster(id, &qui, pos);
        }
        let paire = match self.vie.casiers.get(&qui) {
            Some(p) => *p,
            None => {
                let p = self.nouvelle_paire();
                self.vie.casiers.insert(qui.clone(), p);
                p
            }
        };
        let l = self.vie.malles.entry(paire).or_default();
        l.resize(l.len().max(PLATEAU), None);
        // Un colis attend, et le plateau est vide : il s'y deballe.
        let vide = self.vie.malles.get(&paire).is_some_and(|v| v.iter().all(Option::is_none));
        if vide {
            let arrive = self.vie.colis.get_mut(&qui).filter(|v| !v.is_empty()).map(|v| v.remove(0));
            if let Some((de, slots)) = arrive {
                if let Some(v) = self.vie.malles.get_mut(&paire) {
                    *v = slots;
                    v.resize(v.len().max(PLATEAU), None);
                }
                self.tell(id, &dit("Un colis pour vous, de la part de {}.", &[&de]), INFO);
                self.sound(pos, son::HORN, 0);
            }
        }
        if self.vie.colis.get(&qui).is_some_and(|v| v.is_empty()) {
            self.vie.colis.remove(&qui);
        }
        self.ouvrir_la_paire(id, pos, paire, PLATEAU);
    }

    /// Le destinataire suivant.
    fn adresser(&mut self, id: u32, qui: &str) {
        let autres: Vec<(String, String)> = self.vie.adresses.iter().filter(|(k, _)| k.as_str() != qui).map(|(k, n)| (k.clone(), n.clone())).collect();
        if autres.is_empty() {
            return self.info(id, &dit("Personne d'autre n'a encore ouvert un poste des trois mondes.", &[]));
        }
        let k = self.vie.envois.get(qui).and_then(|a| autres.iter().position(|x| x.0 == *a)).map_or(0, |k| (k + 1) % autres.len());
        self.vie.envois.insert(qui.to_string(), autres[k].0.clone());
        self.info(id, &dit("Pour {}. Une pièce en main, touchez le poste : le colis part.", &[&autres[k].1]));
    }

    /// Le colis part : le plateau passe d'un coup dans la file de l'autre. Une piece le paie.
    fn poster(&mut self, id: u32, qui: &str, pos: [i32; 3]) {
        let Some(vers) = self.vie.envois.get(qui).filter(|v| self.vie.adresses.contains_key(*v)).cloned() else {
            return self.info(id, &dit("À qui ? Accroupi, la main vide, touchez le poste pour choisir.", &[]));
        };
        let plein = self.vie.casiers.get(qui).copied().filter(|p| self.vie.malles.get(p).is_some_and(|v| v.iter().any(Option::is_some)));
        let Some(paire) = plein else {
            return self.info(id, &dit("Votre plateau est vide : ouvrez le poste, et remplissez-le.", &[]));
        };
        // Personne n'y a plus la main (le meme compte peut etre ouvert ailleurs).
        let ouverts: Vec<u32> = self.clients.iter().filter(|(_, c)| matches!(c.window, Win::Jumelle(_, k) if k == paire)).map(|(k, _)| *k).collect();
        for k in ouverts {
            self.close_window(k);
        }
        let Some(slots) = self.vie.malles.get_mut(&paire).map(|v| std::mem::replace(v, vec![None; PLATEAU])) else { return };
        let de = self.vie.adresses.get(qui).cloned().unwrap_or_default();
        self.vie.colis.entry(vers.clone()).or_default().push((de.clone(), slots));
        self.prendre_un(id);
        self.sound(pos, son::HORN, 0);
        let nom = self.vie.adresses.get(&vers).cloned().unwrap_or_default();
        self.info(id, &dit("Le cor sonne, le colis est parti chez {}.", &[&nom]));
        let la: Vec<u32> = self.clients.keys().copied().filter(|k| self.compte_de(*k).is_some_and(|q| q == vers)).collect();
        for k in la {
            self.tell(k, &dit("Un cor de postier sonne pour vous : {} vous envoie un colis. Ouvrez un poste des trois mondes.", &[&de]), INFO);
        }
    }

    // ------------------------------------------------------------------ le pont suspendu

    fn derouler_le_pont(&mut self, id: u32) {
        let Some((p, yaw)) = self.clients.get(&id).map(|c| (Vec3::from(c.pos), c.yaw)) else { return };
        let Some(rangs) = self.plan_du_pont(p, yaw) else {
            return self.info(id, &dit("Il faut se tenir au bord d'un vide, face à l'autre rive, à 48 blocs au plus et à la même hauteur.", &[]));
        };
        debug_assert!(rangs.len() as i32 <= PONT);
        let blocs: Vec<[i32; 3]> = rangs.into_iter().flatten().collect();
        if !blocs.iter().all(|q| self.may_build(id, *q) && self.world.get(*q).is_some_and(|(b, m)| !blocks::solid(b, m))) {
            return self.info(id, &dit("Quelque chose gêne : le pont ne se déroule pas ici.", &[]));
        }
        let long_x = yaw.sin().abs() > yaw.cos().abs();
        for q in &blocs {
            self.world.set(*q, ap::TABLIER, if long_x { 0 } else { 1 });
        }
        let cle = format!("{} {} {} {}", self.dim, blocs[0][0], blocs[0][1], blocs[0][2]);
        self.sound(blocs[0], son::LEVER, 0);
        self.vie.tabliers.insert(cle, blocs);
        self.prendre_un(id);
        self.info(id, &dit("Le pont est déroulé. Accroupi, la main vide, touchez une planche pour le reprendre.", &[]));
    }

    /// Tout le pont revient d'un geste.
    fn enrouler_le_pont(&mut self, id: u32, pos: [i32; 3]) -> bool {
        let mot = format!("{} ", self.dim);
        let Some(cle) = self.vie.tabliers.iter().find(|(k, v)| k.starts_with(&mot) && v.contains(&pos)).map(|x| x.0.clone()) else { return false };
        if !self.may_build(id, pos) {
            return true;
        }
        for q in self.vie.tabliers.remove(&cle).unwrap_or_default() {
            if self.world.get(q).is_some_and(|b| b.0 == ap::TABLIER) {
                self.world.set(q, AIR, 0);
            }
        }
        self.give(id, Stack::new(ap::PONT_SUSPENDU, 1));
        self.sound(pos, son::LEVER, 1);
        true
    }

    // ------------------------------------------------------------------ l'accordeon, le bouquet

    /// Les airs des deux rives, l'un apres l'autre.
    fn accordeon(&mut self, id: u32) {
        let Some(p) = self.clients.get(&id).map(|c| Vec3::from(c.pos)) else { return };
        let k = (self.tick / 20) as usize;
        let (ici, la) = (&shared::suisse::airs::AIRS, &shared::usa::airs::AIRS);
        let air = if k % 2 == 0 { &ici[k / 2 % ici.len()] } else { &la[k / 2 % la.len()] };
        self.jouer_l_air(air, p + Vec3::Y, ACCORDEON_VOIX);
        self.info(id, air.nom);
    }

    /// Trois etages, un par pays : trois fusees, puis cinq, puis sept.
    fn bouquet(&mut self, id: u32) {
        let Some((p, dim)) = self.clients.get(&id).map(|c| (Vec3::from(c.pos) + regard(c) * 3.0, c.dim)) else { return };
        let la = Vec3::new(p.x, self.clients.get(&id).map_or(p.y, |c| c.pos[1]) + 0.5, p.z);
        // Le rouge et le blanc du Japon, le bleu et le rouge d'Amerique, le vert et l'or des alpages.
        const COULEURS: [&[u8]; 3] = [&[14, 0], &[11, 0, 14], &[13, 0, 4]];
        for (e, c) in COULEURS.iter().enumerate() {
            for k in 0..3 + 2 * e {
                let a = k as f64 / (3 + 2 * e) as f64 * std::f64::consts::TAU;
                let r = 0.6 + e as f64 * 0.9;
                self.liens.feux.push((self.tick + e as u64 * 50 + k as u64 * 4, dim, la + Vec3::new(a.sin() * r, 0.0, a.cos() * r), c));
            }
        }
        self.prendre_un(id);
    }

    // ------------------------------------------------------------------ la grande cabine

    pub(crate) fn grandes_portees(&self) -> Vec<Portee> {
        self.vie.grandes.iter().filter(|c| c.0 == self.dim).map(|c| (c.1, c.2)).collect()
    }

    fn accrocher_la_cabine(&mut self, id: u32, p: [i32; 3]) {
        let avant = self.liens.pylones.remove(&id).filter(|a| a.0 == self.dim && self.world.get(a.1).is_some_and(|b| b.0 == ap::PYLONE)).map(|a| a.1);
        let Some(a) = avant.filter(|a| *a != p) else {
            if avant.is_none() {
                self.liens.pylones.insert(id, (self.dim, p));
                self.info(id, &dit("Le grand câble est accroché. L'autre pylône, à présent.", &[]));
                self.sound(p, son::LEVER, 1);
            }
            return;
        };
        let portee = (a.min(p), a.max(p));
        let long = cables::longueur(portee);
        let pris = self.vie.cables.iter().any(|c| c.0 == self.dim && [c.1, c.2].iter().any(|q| *q == a || *q == p)) || self.vie.grandes.iter().any(|c| c.0 == self.dim && [c.1, c.2].iter().any(|q| *q == a || *q == p));
        if long > cables::GRANDE_PORTEE {
            return self.info(id, &dit("C'est trop loin : {} blocs, et le grand câble en tient 160.", &[&(long as i32).to_string()]));
        }
        if pris || (p[0] - a[0]).abs().max((p[2] - a[2]).abs()) < 12 {
            return self.info(id, &dit("Ces pylônes portent déjà un câble, ou sont trop près l'un de l'autre.", &[]));
        }
        let n = long as i32;
        let gene = (4..n - 3).find_map(|i| {
            let c = Vec3::from(cables::point(portee, i as f64 / n as f64));
            (0..=3).map(|d| case(c - Vec3::Y * d as f64)).find(|q| self.world.get(*q).is_some_and(|(b, m)| b != ap::PYLONE && blocks::solid(b, m)))
        });
        if gene.is_some() {
            return self.info(id, &dit("Un arbre ou un rocher gêne le passage de la cabine.", &[]));
        }
        self.vie.grandes.insert((self.dim, portee.0, portee.1));
        self.prendre_un(id);
        self.sound(p, son::SMITH, 1);
        self.info(id, &dit("La grande cabine est en ligne : elle va et vient, et attend un peu à chaque bout.", &[]));
    }

    /// Ou est la cabine de cette portee a ce tick : elle part, ralentit, attend, revient.
    fn place_de_la_cabine(&self, p: Portee) -> (Vec3, f64) {
        let long = cables::longueur(p);
        let trajet = long * 1.5 / ALLURE;
        let t = (self.tick as f64).rem_euclid(2.0 * (trajet + ARRET));
        let (s, retour) = if t < ARRET { (0.0, false) } else if t < ARRET + trajet { ((t - ARRET) / trajet, false) } else if t < 2.0 * ARRET + trajet { (1.0, true) } else { (1.0 - (t - 2.0 * ARRET - trajet) / trajet, true) };
        let u = s * s * (3.0 - 2.0 * s);
        let c = Vec3::from(cables::point(p, u));
        let cap = ((p.1[0] - p.0[0]) as f64).atan2((p.1[2] - p.0[2]) as f64);
        // Pres d'un pylone, elle s'ecarte pour s'y ranger.
        let bord = (u.min(1.0 - u) * long / 8.0).min(1.0);
        let e = ECART * (1.0 - bord * bord * (3.0 - 2.0 * bord));
        let _ = retour;
        (c + Vec3::new(cap.cos() * e, -cables::PENDANT, -cap.sin() * e), cap)
    }

    fn tick_grandes_cabines(&mut self) {
        let portees = self.grandes_portees();
        if portees.is_empty() && self.liens.cabines.is_empty() {
            return;
        }
        if self.tick % 20 == 3 {
            // Un pylone abattu : la cabine revient au pied de l'autre, et ses passagers avec elle.
            for p in &portees {
                let debout = |q: [i32; 3]| self.world.get(q).is_none_or(|b| b.0 == ap::PYLONE);
                if debout(p.0) && debout(p.1) {
                    continue;
                }
                self.vie.grandes.remove(&(self.dim, p.0, p.1));
                let la = if debout(p.0) { p.1 } else { p.0 };
                self.spawn_drop(milieu(la) + Vec3::Y * 0.6, Vec3::Y * 1.5, Stack::new(ap::GRANDE_CABINE, 1), 0.5);
            }
        }
        let portees = self.grandes_portees();
        let joueurs = self.presents();
        let ici: HashSet<u32> = self.mobs.iter().filter(|m| m.kind == mk::GRANDE_CABINE && !m.dead && m.hp > 0.0).map(|m| m.id).collect();
        for p in &portees {
            let (la, yaw) = self.place_de_la_cabine(*p);
            let vu = joueurs.iter().any(|(_, q)| q.distance(la) < 180.0);
            let deja = self.liens.cabines.iter().find(|(id, q)| **q == *p && ici.contains(id)).map(|x| *x.0);
            match deja {
                None if vu && self.tick % 20 == 3 => {
                    if let Some(id) = self.spawn_vehicle(mk::GRANDE_CABINE, la, yaw) {
                        self.liens.cabines.insert(id, *p);
                    }
                }
                Some(id) => {
                    if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                        let pas = la - m.pos;
                        m.vel = if pas.length() < 3.0 { pas / DT } else { Vec3::ZERO };
                        (m.pos, m.yaw, m.dead) = (la, yaw, !vu && m.ride.seats.is_empty());
                    }
                }
                _ => {}
            }
        }
        // Celles dont le cable n'est plus la descendent leurs passagers au sol.
        let (dim_ids, tous): (Vec<u32>, Vec<u32>) = (ici.iter().copied().collect(), self.liens.cabines.keys().copied().collect());
        for id in dim_ids {
            if self.liens.cabines.get(&id).is_some_and(|p| portees.contains(p)) {
                continue;
            }
            let Some(k) = self.mobs.iter().position(|m| m.id == id) else { continue };
            let bas = self.mobs[k].pos - Vec3::Y * 0.11;
            let pose = self.world.get(case(bas)).is_none_or(|(b, m)| b == WATER || blocks::solid(b, m));
            if pose || self.mobs[k].ride.seats.is_empty() {
                self.unseat_all(id);
                self.mobs[k].dead = true;
                self.liens.cabines.remove(&id);
            } else {
                (self.mobs[k].pos, self.mobs[k].vel) = (bas, Vec3::ZERO);
            }
        }
        let ailleurs: HashSet<u32> = self.parked.values().flat_map(|r| r.mobs.iter().map(|m| m.id)).collect();
        for id in tous {
            if !ici.contains(&id) && !ailleurs.contains(&id) && !self.mobs.iter().any(|m| m.id == id) {
                self.liens.cabines.remove(&id);
            }
        }
    }

    // ------------------------------------------------------------------ le battement

    /// Chaque tick, dans chaque monde.
    pub(crate) fn tick_liens(&mut self) {
        self.tick_grandes_cabines();
        let (tick, dim) = (self.tick, self.dim);
        if self.liens.feux.iter().any(|f| f.0 <= tick && f.1 == dim) {
            let (partent, restent): (Vec<_>, Vec<_>) = std::mem::take(&mut self.liens.feux).into_iter().partition(|f| f.0 <= tick && f.1 == dim);
            self.liens.feux = restent;
            for (_, _, p, c) in partent {
                self.fusee(p, c);
            }
        }
        if tick % 40 == 13 {
            self.regarder_par_l_escarboucle();
        }
        if tick % 100 == 57 {
            let vitraux: Vec<[i32; 3]> = self.world.signal.iter().filter(|p| self.world.get(**p).is_some_and(|b| b.0 == ap::VITRAIL_HEURES)).copied().collect();
            for p in vitraux {
                self.teinter(p);
            }
            let world = &self.world;
            self.liens.convives.retain(|(d, p), _| *d != dim || world.get(*p).is_none_or(|b| b.0 == ap::BANQUET));
        }
    }

    /// L'escarboucle, en main : on voit dans le noir, et on respire l'eau comme la vouivre.
    fn regarder_par_l_escarboucle(&mut self) {
        let dim = self.dim;
        let ceux: Vec<u32> = self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.dim == dim && (c.held() == Some(ap::ESCARBOUCLE) || c.offhand.is_some_and(|s| s.id == ap::ESCARBOUCLE))).map(|x| *x.0).collect();
        for id in ceux {
            // Plus de dix secondes : en deca, la vision nocturne clignote.
            self.give_effect(id, Effect::new(fx::NIGHT_VISION, 0, 280));
            self.give_effect(id, Effect::new(fx::WATER_BREATHING, 0, 100));
        }
    }

    /// Ce que fait un mets d'ici une fois avale.
    pub(crate) fn avale(&mut self, id: u32, quoi: items::Id) {
        if quoi != ap::CHOCOLAT_ERABLE {
            return;
        }
        let fin = self.tick + 3600;
        if let Some(c) = self.clients.get_mut(&id) {
            (c.frozen, c.chaud, c.stats_dirty) = (0, c.chaud.max(fin), true);
        }
    }

    /// Dormir sous la couverture de refuge tient chaud, en altitude et sur la glace.
    pub(crate) fn sous_la_couverture(&mut self, id: u32) {
        let fin = self.tick + 12_000;
        if let Some(c) = self.clients.get_mut(&id).filter(|c| c.held() == Some(ap::COUVERTURE_REFUGE)) {
            (c.frozen, c.chaud, c.stats_dirty) = (0, c.chaud.max(fin), true);
        }
    }
}

/// Les pays d'un vitrail, dans l'ordre ou le jeu les a recus.
fn pays_du_vitrail(k: u8) -> Option<Terre> {
    shared::terre::toutes().into_iter().filter(|t| shared::terre::nation(*t).is_some()).nth(k as usize)
}
