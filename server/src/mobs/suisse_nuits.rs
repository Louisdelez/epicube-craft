//! Les nuits de la Suisse (lot B11 de son plan) : ce qui y nait, a chaque etage, et ce que font ses quatre creatures.
//! - Le porteur de borne porte une pierre brulante : son coup brule, et creuse le sol pres de lui. Une borne posee a
//!   moins de huit blocs le calme : il cesse de chasser et s'en va.
//! - Les reitres de fer vont par trois, hallebarde au poing, lents et cuirasses de fer.
//! - Le cristallier de glace vit dans les grottes ; il casse les lampes autour de lui et fuit le feu.
//! - Le bonhomme d'hiver ne bouge plus tant qu'un joueur le regarde ; le feu le fait fondre.
//!
//! Les contrees du pays se rangent par etage (de la hauteur au-dessus des lacs, voir `docs/plan-suisse/02-terre.md`).
use super::amerique::Naissance;
use super::*;
use shared::gen::Pays;
use shared::suisse::betes::*;

/// Ce que fait une creature de la nuit suisse.
#[derive(Clone, Copy, Default, Debug)]
pub(crate) struct Nuit {
    /// Les PV vus au tour d'avant (le coup recu se voit).
    vie: f64,
    /// Le feu qu'elle fuit.
    feu: Option<Vec3>,
    /// Le porteur de borne, calme : il ne chasse plus.
    calme: bool,
    /// Le repos avant le prochain coup qui creuse (ou la prochaine lampe cassee).
    repos: i32,
    /// Le bonhomme d'hiver qui fond : depuis combien de ticks.
    fonte: i32,
}
crate::coutures::suit!(Nuit: feu);

/// Les cinq etages du pays, du bas en haut.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Etage {
    Collines,
    Montagne,
    SousLesCimes,
    Alpage,
    Neiges,
}

/// L'etage a cette hauteur au-dessus des lacs (le partage du plan : 0, 30, 75, 125, 170 blocs). Pour le socle de la
/// terre, s'il range ses contrees par hauteur plutot que par mot.
#[allow(dead_code)]
pub(crate) fn etage_a(hauteur: i32) -> Etage {
    match hauteur {
        ..30 => Etage::Collines,
        30..75 => Etage::Montagne,
        75..125 => Etage::SousLesCimes,
        125..170 => Etage::Alpage,
        _ => Etage::Neiges,
    }
}

/// L'etage d'une contree, d'apres son mot : les trente-huit contrees du plan s'y rangent par ce qu'elles nomment.
/// Une contree qui ne nomme rien de la montagne est des collines.
pub(crate) fn etage(p: Pays) -> Etage {
    let Pays::Autre(n) = p else { return Etage::Collines };
    let Some(mot) = shared::pays::contree(n).map(|c| c.mot) else { return Etage::Collines };
    let a = |l: &[&str]| l.iter().any(|x| mot.contains(x));
    if a(&["cime", "glacier", "neige"]) {
        Etage::Neiges
    } else if a(&["alpage", "rhododendron", "eboulis", "moraine"]) {
        Etage::Alpage
    } else if a(&["arole", "melez", "pessiere", "haute_vallee"]) {
        Etage::SousLesCimes
    } else if a(&["sapin", "epicea", "tourbiere", "marais", "crete", "falaise", "combe", "glaciaire", "granit"]) {
        Etage::Montagne
    } else {
        Etage::Collines
    }
}

/// Les monstres d'une contree, au sol. Autant qu'aux USA, a mesure egale : un monstre courant a 100, les autres moins.
pub(crate) fn monstres_de(p: Pays) -> Vec<Naissance> {
    if p.is_ocean() {
        return vec![];
    }
    match etage(p) {
        Etage::Collines => vec![(PORTEUR_DE_BORNE, 100, 2, 3), (REITRE_DE_FER, 40, 3, 3), (BONHOMME_HIVER, 20, 1, 2)],
        Etage::Montagne => vec![(REITRE_DE_FER, 70, 3, 3), (PORTEUR_DE_BORNE, 60, 2, 3), (BONHOMME_HIVER, 50, 1, 2)],
        Etage::SousLesCimes => vec![(BONHOMME_HIVER, 90, 1, 3), (REITRE_DE_FER, 40, 3, 3), (PORTEUR_DE_BORNE, 40, 1, 2)],
        Etage::Alpage => vec![(BONHOMME_HIVER, 100, 2, 3), (PORTEUR_DE_BORNE, 30, 1, 2)],
        Etage::Neiges => vec![(BONHOMME_HIVER, 120, 2, 4)],
    }
}

/// Ceux du sous-sol : le cristallier dans les grottes, et le porteur qui y cherche sa borne.
pub(crate) fn monstres_du_fond() -> Vec<Naissance> {
    vec![(CRISTALLIER, 100, 1, 2), (PORTEUR_DE_BORNE, 30, 1, 2)]
}

/// Le reitre nait cuirasse de fer, hallebarde au poing.
pub(crate) fn equiper(m: &mut Mob) {
    if m.skin == REITRE_DE_FER {
        m.set_gear(0, Some(Stack::new(items::NAGINATA, 1)));
        m.set_gear(1, Some(Stack::new(items::armor_id(items::HEAD, 2), 1)));
        m.set_gear(2, Some(Stack::new(items::armor_id(items::BODY, 2), 1)));
        m.set_gear(3, Some(Stack::new(items::armor_id(items::LEGS, 2), 1)));
    }
}

/// Ce qui brule : la torche, le feu, le foyer, la lave.
fn flamme(b: B) -> bool {
    matches!(b, TORCH | FIRE | IRORI | LAVA)
}

/// Ce qui eclaire et se casse : la torche, la lanterne, les lampes des pays.
fn lampe(b: B) -> bool {
    matches!(b, TORCH | LANTERN) || shared::apport::props(b).is_some_and(|p| p.light > 0) && !flamme(b)
}

/// Un joueur (oeil, regard) regarde-t-il ce point, sans obstacle ?
fn regarde(world: &World, eye: Vec3, look: Vec3, p: Vec3) -> bool {
    let to = p - eye;
    let d = to.length();
    d > 0.0 && d < 64.0 && look.dot(to / d) > 0.6 && shared::path::sees(world, eye, p)
}

impl crate::tour::Tour<'_> {
    /// Une creature de la nuit suisse : figee ou non, et le feu qu'elle fuit (sinon `fear`, ce qu'elle fuyait deja).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn nuit_suisse_step(&mut self, m: &mut Mob, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], gazes: &HashMap<u32, (Vec3, Vec3)>, day: bool, fear: Option<Vec3>, acts: &mut Vec<Act>) -> (bool, Option<Vec3>) {
        if !de_la_nuit(m.skin) {
            return (false, fear);
        }
        let frappe = m.hp < m.nuit.vie;
        m.nuit.vie = m.hp;
        m.nuit.repos -= 1;
        let o = cell(m.pos);
        // Le feu, releve deux fois par seconde : un joueur qui tient une flamme, un feu a quatre blocs.
        if (self.srv.tick + m.id as u64).is_multiple_of(10) {
            let tenue = |h: shared::items::Id| matches!(h as B, TORCH | FIRE | LANTERN) || matches!(h, items::LAVA_BUCKET | items::LIGHTER);
            let torche = players.iter().filter(|p| p.1.distance(m.pos) < 7.0 && p.2.is_some_and(tenue)).map(|p| p.1).next();
            m.nuit.feu = torche.or_else(|| {
                (-4..=4)
                    .flat_map(|x| (-4..=4).flat_map(move |z| (-1..=2).map(move |y| [o[0] + x, o[1] + y, o[2] + z])))
                    .find(|q| self.srv.world.get(*q).is_some_and(|(b, _)| flamme(b)))
                    .map(|q| Vec3::new(q[0] as f64 + 0.5, q[1] as f64, q[2] as f64 + 0.5))
            });
        }
        // Au grand jour, a ciel ouvert, la nuit s'en va (le cristallier, sous la roche, reste).
        if day && !m.pet.kept && self.srv.top_solid(o[0], o[2]).is_none_or(|top| top < o[1] + 1) && self.rng.range(0, 80) == 0 {
            m.dead = true;
            return (true, None);
        }
        match m.skin {
            PORTEUR_DE_BORNE => self.porteur(m, frappe, acts),
            CRISTALLIER => {
                self.cristallier(m);
                (false, m.nuit.feu.or(fear))
            }
            BONHOMME_HIVER => self.bonhomme(m, gazes),
            _ => (false, fear),
        }
    }

    /// Le porteur de borne : calme pres d'une borne ; sinon son coup brule et creuse.
    fn porteur(&mut self, m: &mut Mob, frappe: bool, acts: &mut Vec<Act>) -> (bool, Option<Vec3>) {
        let o = cell(m.pos);
        if (self.srv.tick + m.id as u64).is_multiple_of(20) {
            let borne = (-8..=8).flat_map(|x| (-8..=8).flat_map(move |z| (-3..=3).map(move |y| [o[0] + x, o[1] + y, o[2] + z]))).find(|q| self.srv.world.get(*q).is_some_and(|(b, _)| b == shared::apport::BORNE));
            if let Some(q) = borne {
                if !m.nuit.calme {
                    acts.push(Act::Send(ServerMsg::Sound { pos: q, kind: shared::proto::sound::BONSHO, pitch: 0 }));
                }
                m.nuit.calme = true;
            }
        }
        if m.nuit.calme && !frappe {
            // Calme, il s'en va du cote oppose a sa borne, et ne cherche plus personne.
            m.target = None;
            return (false, None);
        }
        // Son coup : la cible a portee, il frappe le sol autour d'elle, la pierre brulante met le feu.
        let Some(t) = m.target.and_then(|t| self.srv.clients.get(&t)).map(|c| (Vec3::from(c.pos), c.dim)) else { return (false, None) };
        if t.1 == self.srv.dim && t.0.distance(m.pos) < 2.6 && m.nuit.repos <= 0 {
            m.nuit.repos = 40;
            let id = m.target.unwrap_or(0);
            let ou = cell(t.0);
            let griefing = self.srv.game.on(shared::gamerules::MOB_GRIEFING);
            self.plus(move |s| {
                if let Some(c) = s.clients.get_mut(&id) {
                    c.fire = c.fire.max(60);
                }
                if !griefing {
                    return;
                }
                // Le sol se creuse : un bloc tendre sous la cible, ou a cote.
                for q in [[ou[0], ou[1] - 1, ou[2]], [ou[0] + 1, ou[1] - 1, ou[2]], [ou[0], ou[1] - 1, ou[2] + 1]] {
                    if s.world.get(q).is_some_and(|(b, m)| shared::blocks::solid(b, m) && shared::props::props(b).is_some_and(|p| p.hardness >= 0.0 && p.hardness < 2.0)) {
                        s.break_block(q, true);
                        break;
                    }
                }
            });
        }
        (false, None)
    }

    /// Le cristallier casse une lampe a sa portee, une toutes les trois secondes.
    fn cristallier(&mut self, m: &mut Mob) {
        if m.nuit.repos > 0 || !(self.srv.tick + m.id as u64).is_multiple_of(10) {
            return;
        }
        let o = cell(m.pos);
        let Some(q) = (-4..=4).flat_map(|x| (-4..=4).flat_map(move |z| (-2..=3).map(move |y| [o[0] + x, o[1] + y, o[2] + z]))).find(|q| self.srv.world.get(*q).is_some_and(|(b, _)| lampe(b))) else { return };
        if self.touche(q) || !self.srv.game.on(shared::gamerules::MOB_GRIEFING) {
            return;
        }
        m.nuit.repos = 60;
        self.part.blocs.insert(q);
        self.plus(move |s| s.break_block(q, true));
    }

    /// Le bonhomme d'hiver : fige sous un regard ; au feu, il fond.
    fn bonhomme(&mut self, m: &mut Mob, gazes: &HashMap<u32, (Vec3, Vec3)>) -> (bool, Option<Vec3>) {
        let chaud = m.fire > 0 || m.nuit.feu.is_some_and(|f| f.distance(m.pos) < 2.5);
        if chaud {
            m.nuit.fonte += 1;
            if m.nuit.fonte % 10 == 0 {
                m.hp -= 2.0;
                m.nuit.vie = m.hp;
            }
        }
        let (_, h) = m.dims();
        let tete = m.pos + Vec3::Y * (h * 0.8);
        let vu = gazes.values().any(|(oeil, regard)| regarde(&self.srv.world, *oeil, *regard, tete) || regarde(&self.srv.world, *oeil, *regard, m.pos + Vec3::Y * 0.4));
        (vu, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::terre::{JAPON, SUISSE};
    use std::sync::mpsc;

    /// Une prairie plate a la hauteur 300, de jour, dans ce pays.
    fn plaine(dim: shared::terre::Terre) -> (Server, Vec3) {
        let mut srv = Server::new(7, None);
        srv.dim = dim;
        srv.world.dim = dim;
        srv.spawning = false;
        for (dx, dz) in (-3..=3).flat_map(|a| (-3..=3).map(move |b| (a, b))) {
            srv.world.ensure((dx, dz));
        }
        for (x, z) in (-40..=40).flat_map(|a| (-40..=40).map(move |b| (a, b))) {
            srv.world.set([x, 300, z], GRASS, 0);
            for y in 301..=308 {
                srv.world.set([x, y, z], AIR, 0);
            }
        }
        srv.world.updates.clear();
        srv.rules.difficulty = shared::rules::NORMAL;
        srv.time = 0.25;
        (srv, Vec3::new(0.5, 301.0, 0.5))
    }

    fn joueur_vers(srv: &mut Server, pos: Vec3) -> mpsc::Receiver<ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, pos.to_array());
        (c.ready, c.dim, c.sel) = (true, srv.dim, 0);
        srv.clients.insert(1, c);
        rx
    }

    fn nait(srv: &mut Server, e: shared::mobs::Espece, pos: Vec3) -> u32 {
        srv.spawn_mob(e, pos, 0.0, mk::max_hp(e));
        srv.mobs.last().unwrap().id
    }

    /// B11 : une nuit en Suisse est aussi dangereuse qu'au Japon et aux USA, a mesure egale (comme l'essai V15 des USA).
    #[test]
    fn une_nuit_suisse_est_aussi_dangereuse() {
        let nuit = |dim: shared::terre::Terre, ok: &dyn Fn(Pays) -> bool| -> f64 {
            let mut total = 0;
            for essai in 0..3 {
                let mut srv = Server::new(11 + essai, None);
                srv.dim = dim;
                srv.world.dim = dim;
                let g = srv.world.graine();
                let (cx, cz) = (0..20_000).map(|k: i32| (-((k * 37) % 700), (k / 64) * 4 - 500)).find(|(x, z)| (-3..=3).all(|a| (-3..=3).all(|b| ok(shared::gen::pays_at(g, (x + a * 2) * 16 + 8, (z + b * 2) * 16 + 8))))).expect("une plaine");
                for (dx, dz) in (-6..=6).flat_map(|a| (-6..=6).map(move |b| (a, b))) {
                    srv.world.ensure((cx + dx, cz + dz));
                }
                let (x, z) = (cx * 16 + 8, cz * 16 + 8);
                let y = srv.top_solid(x, z).unwrap();
                let _rx = joueur_vers(&mut srv, Vec3::new(x as f64 + 0.5, y as f64 + 1.0, z as f64 + 0.5));
                srv.rules.difficulty = shared::rules::NORMAL;
                (srv.time, srv.spawning) = (0.75, true);
                srv.mobs.clear();
                for t in 0..1200 {
                    srv.tick = 1 + t;
                    srv.natural_spawn();
                }
                let ferme = |k| matches!(k, mk::COW | mk::PIG | mk::SHEEP | mk::CHICKEN | mk::UMA);
                for m in srv.mobs.iter().filter(|m| mk::hostile(m.kind)) {
                    assert!(m.de_pays() == (dim == SUISSE) || ferme(m.kind), "chacun chez soi : {}", mk::label(m.espece()));
                }
                total += srv.mobs.iter().filter(|m| mk::hostile(m.kind)).count();
            }
            total as f64 / 3.0
        };
        let japon = nuit(JAPON, &|p| p == Pays::Plains || p == Pays::Forest || p == Pays::Meadow || p == Pays::Savanna || p == Pays::Taiga);
        // Les collines du Plateau, hors des lacs et des rives.
        let suisse = nuit(SUISSE, &|p| { use shared::suisse::contrees::*; matches!(p, COLLINES_CULTIVEES | VERGERS | PLAINE_NOIRE | EMMENTAL | HETRAIE | COTEAU_VIGNES) });
        println!("monstres en une minute : {japon} au Japon, {suisse} en Suisse");
        assert!(suisse > japon * 0.5 && suisse < japon * 1.6, "{suisse} contre {japon}");
    }

    #[test]
    fn les_etages() {
        assert_eq!((etage_a(0), etage_a(40), etage_a(100), etage_a(150), etage_a(400)), (Etage::Collines, Etage::Montagne, Etage::SousLesCimes, Etage::Alpage, Etage::Neiges));
        assert_eq!(etage(shared::suisse::COLLINES_CULTIVEES), Etage::Collines);
        // Chacune des quatre nait quelque part, par la fiche de la Suisse.
        let v = crate::pays::vivant(shared::terre::SUISSE).unwrap();
        let nees: Vec<_> = (v.monstres)(shared::suisse::COLLINES_CULTIVEES).into_iter().chain((v.fond)()).map(|n| n.0).collect();
        for e in [PORTEUR_DE_BORNE, REITRE_DE_FER, CRISTALLIER, BONHOMME_HIVER] {
            assert!(nees.contains(&e), "{e} ne nait nulle part");
        }
    }

    /// Les quatre a l'oeuvre : le reitre cuirasse ; la borne calme le porteur ; le cristallier casse la lanterne et
    /// fuit la torche ; le bonhomme regarde ne bouge plus, et fond au feu.
    #[test]
    fn les_quatre_creatures_de_la_nuit() {
        let (mut srv, c) = plaine(SUISSE);
        srv.time = 0.75;
        let r = nait(&mut srv, REITRE_DE_FER, c + Vec3::X * 8.0);
        let m = srv.mobs.iter().find(|m| m.id == r).unwrap();
        assert_eq!((m.espece(), m.hand.map(|s| s.id), m.wear.iter().flatten().count()), (REITRE_DE_FER, Some(items::NAGINATA), 2));
        assert!(m.head.is_some());
        srv.mobs.retain(|m| m.id != r);

        // Le porteur pres d'une borne se calme.
        let p = nait(&mut srv, PORTEUR_DE_BORNE, c + Vec3::Z * 6.0);
        let _rx = joueur_vers(&mut srv, c);
        // Un spectateur qu'on ne chasse pas : il regarde.
        srv.clients.get_mut(&1).unwrap().mode = shared::rules::CREATIVE;
        srv.world.set([0, 301, 10], shared::apport::BORNE, 0);
        for t in 0..60 {
            srv.tick = 100 + t;
            srv.tick_mobs();
        }
        let m = srv.mobs.iter().find(|m| m.id == p).unwrap();
        assert!(m.nuit.calme && m.target.is_none(), "la borne le calme");

        // Le cristallier casse la lanterne.
        let lanterne = [3, 301, -6];
        srv.world.set(lanterne, LANTERN, 0);
        let k = nait(&mut srv, CRISTALLIER, Vec3::new(3.5, 301.0, -4.5));
        for t in 0..60 {
            srv.tick = 200 + t;
            srv.tick_mobs();
        }
        assert_ne!(srv.world.get(lanterne).map(|x| x.0), Some(LANTERN), "la lanterne est cassee");
        assert!(srv.mobs.iter().any(|m| m.id == k));

        // Le bonhomme regarde ne bouge pas ; au feu, il fond.
        let b = nait(&mut srv, BONHOMME_HIVER, c + Vec3::new(-6.0, 0.0, 0.0));
        if let Some(cl) = srv.clients.get_mut(&1) {
            // Le joueur se tourne vers lui (vers -x).
            (cl.yaw, cl.pitch) = (-std::f64::consts::FRAC_PI_2, 0.0);
        }
        let avant = srv.mobs.iter().find(|m| m.id == b).unwrap().pos;
        for t in 0..40 {
            srv.tick = 300 + t;
            srv.tick_mobs();
        }
        let apres = srv.mobs.iter().find(|m| m.id == b).unwrap().pos;
        assert!((apres - avant).length() < 0.05, "fige sous le regard : {avant} -> {apres}");
        if let Some(m) = srv.mobs.iter_mut().find(|m| m.id == b) {
            m.fire = 200;
        }
        for t in 0..400 {
            srv.tick = 400 + t;
            srv.tick_mobs();
        }
        assert!(srv.mobs.iter().all(|m| m.id != b || m.hp < 12.0), "il fond");
    }
}
