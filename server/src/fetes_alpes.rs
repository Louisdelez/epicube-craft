//! Ce qui bouge pendant les fetes des Alpes (lot G12 ; leur liste, leurs airs et leur decor sont dans
//! `shared::suisse::ouvrages`, le reste dans `fetes`) :
//! - les cloches font fondre l'hiver pose sur la place ;
//! - a quatre heures du matin les lampes s'eteignent, et l'on defile, le lampion a la main ;
//! - le bonhomme de neige brule sur son bucher ; plus sa tete saute vite, plus le temps sera beau ;
//! - le troupeau fleuri fait le tour de la place, la reine devant, puis monte (ou arrive) ;
//! - des feux s'allument sur les hauteurs ;
//! - des gens masques vont de porte en porte : on leur ouvre.
use super::*;
use crate::commune::{cle, BOURG};
use glam::DVec3 as Vec3;
use shared::apport as ap;
use shared::fetes::Jeu;
use shared::mobs as mk;
use shared::suisse::{airs, betes};
use shared::usa::dits::dit;
use shared::villages::Village;

/// L'etiquette des betes du cortege : elles repartent avec lui.
pub(crate) const CORTEGE: &str = "cortege";
/// Quatre heures du matin (l'aube est a six heures), et quand on rallume.
const NOIR: std::ops::Range<f64> = 21_900.0..23_400.0;
const VISITES: std::ops::Range<f64> = 12_400.0..17_000.0;
const MARCHE: std::ops::Range<f64> = 9000.0..15_600.0;
/// On reste vingt secondes devant chaque porte.
const A_LA_PORTE: u64 = 400;
/// Le bonhomme : on allume a six heures du soir ; sa tete tient de dix secondes a deux minutes.
const ON_ALLUME: f64 = 12_000.0;

/// Ce qui est en cours : ou va chaque habitant du cortege, le bonhomme qui brule, le tour des portes.
#[derive(Default)]
pub(crate) struct EnFete {
    pub buts: HashMap<u32, (Vec3, Vec3)>,
    /// Par village : quand le bucher a pris, quand la tete saute.
    pub bonhommes: HashMap<String, (u64, u64)>,
    pub masques: HashMap<String, Masques>,
    pub troupeaux: HashMap<String, Vec<u32>>,
}

#[derive(Default)]
pub(crate) struct Masques {
    gens: Vec<u32>,
    portes: Vec<[i32; 3]>,
    pub ici: Option<([i32; 3], u64)>,
    faites: Vec<[i32; 3]>,
}

fn milieu(p: [i32; 3]) -> Vec3 {
    Vec3::new(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5)
}

/// Le cortege du troupeau : ou il est apres `s` blocs. Il tourne autour de la place, puis s'en va vers `cap`.
fn route(place: Vec3, cap: f64, s: f64) -> Vec3 {
    const R: f64 = 11.0;
    const TOURS: f64 = R * std::f64::consts::TAU * 2.0;
    let au_bord = |a: f64, r: f64| place + Vec3::new(a.cos() * r, 0.0, a.sin() * r);
    if s < TOURS { au_bord(cap + s / R, R) } else { au_bord(cap, R + s - TOURS) }
}

impl Server {
    /// Tous les dix ticks, pour chaque village pres d'un joueur : la fete de ce soir-la, ou ce qu'elle a laisse.
    pub(crate) fn fetes_des_alpes(&mut self, v: &Village) {
        let cle = cle(self.dim, v);
        let t = self.heure_du_jour();
        let jeu = self.fete(self.jour_ici()).map(|f| f.jeu);
        let place = Vec3::new(v.site[0] as f64 + 0.5, v.site[1] as f64 + 1.0, v.site[2] as f64 + 0.5);
        if jeu == Some(Jeu::Lanternes) && NOIR.contains(&t) {
            self.defiler_dans_le_noir(v, &cle, place, t);
        } else if self.vie.eteintes.contains_key(&cle) {
            self.rallumer(&cle, place);
        }
        if jeu == Some(Jeu::Visiteurs) && VISITES.contains(&t) {
            self.aller_de_porte_en_porte(v, &cle, place);
        } else if let Some(m) = self.alpes.fete.masques.remove(&cle) {
            self.rentrer_chez_soi(&m.gens);
        }
        match jeu {
            Some(Jeu::Troupeau { monte }) if MARCHE.contains(&t) => self.promener_le_troupeau(&cle, place, t, monte),
            _ => {
                if let Some(l) = self.alpes.fete.troupeaux.remove(&cle) {
                    self.fin_du_cortege(&l);
                }
            }
        }
        if jeu == Some(Jeu::Bonhomme) && t >= ON_ALLUME {
            self.bruler_le_bonhomme(&cle, place);
        } else {
            self.alpes.fete.bonhommes.remove(&cle);
        }
        if let Some(Jeu::Feux(couleurs)) = jeu.filter(|_| (12_300.0..18_000.0).contains(&t)) {
            self.feux_sur_les_hauteurs(v, &cle, place, couleurs, t);
        }
    }

    /// Les gens qui defilent, jusqu'a `n`, les plus proches de la place d'abord ; ils se levent s'ils dormaient.
    fn du_village(&mut self, place: Vec3, n: usize) -> Vec<u32> {
        let mut l: Vec<(f64, u32)> = self.mobs.iter().filter(|m| m.kind == mk::VILLAGER && m.age >= 0.0 && m.hp > 0.0 && m.tags.is_empty()).map(|m| (m.pos.distance(place), m.id)).filter(|x| x.0 <= BOURG).collect();
        l.sort_by(|a, b| a.0.total_cmp(&b.0));
        l.truncate(n);
        l.into_iter().map(|x| x.1).collect()
    }

    fn marche_vers(&mut self, id: u32, but: Vec3, regarde: Vec3) {
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
            m.folk.asleep = false;
            self.alpes.fete.buts.insert(id, (but, regarde));
        }
    }

    /// La fete est finie pour eux : on pose masques et lampions.
    fn rentrer_chez_soi(&mut self, gens: &[u32]) {
        for id in gens {
            self.alpes.fete.buts.remove(id);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == *id) {
                m.head = m.head.filter(|s| s.id != ap::MASQUE_FETE);
                m.hand = m.hand.filter(|s| s.id != ap::LAMPION as items::Id && s.id != ap::SONNAILLE);
            }
        }
    }

    // ------------------------------------------------------------------------------------- quatre heures du matin

    fn defiler_dans_le_noir(&mut self, v: &Village, cle: &str, place: Vec3, t: f64) {
        if !self.vie.eteintes.contains_key(cle) {
            // On eteint tout : chaque lampe est notee, et reviendra a sa place.
            let mut l = Vec::new();
            for y in -8..=24 {
                for z in -56..=56 {
                    for x in -56..=56 {
                        let p = [v.site[0] + x, v.site[1] + y, v.site[2] + z];
                        if let Some((b, m)) = self.world.get(p).filter(|(b, _)| lampe(*b)) {
                            l.push((p, b, m));
                        }
                    }
                }
            }
            // Le registre d'abord : si le jeu s'arrete la, on rallumera.
            self.vie.eteintes.insert(cle.to_string(), l.clone());
            for (p, _, _) in &l {
                self.world.set(*p, AIR, 0);
            }
            self.sound([v.site[0], v.site[1] + 1, v.site[2]], shared::proto::sound::BONSHO, 0);
            self.dire_au_bourg(place, &dit("Quatre heures sonnent. Toutes les lampes s'éteignent, d'un coup. Il ne reste que les lampions, puis les fifres.", &[]));
            self.jouer_l_air(airs::FIFRES, place + Vec3::Y, shared::fetes::CLOCHETTES);
        }
        if self.tick % 600 < 10 {
            self.jouer_l_air(airs::FIFRES, place + Vec3::Y, shared::fetes::CLOCHETTES);
        }
        let gens = self.du_village(place, 24);
        let n = gens.len().max(1) as f64;
        for (k, id) in gens.into_iter().enumerate() {
            let a = (t - NOIR.start) * 0.0045 + k as f64 / n * std::f64::consts::TAU;
            let but = place + Vec3::new(a.cos() * 9.0, 0.0, a.sin() * 9.0);
            self.marche_vers(id, but, but + Vec3::new(-a.sin(), 0.0, a.cos()));
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.hand = Some(Stack::new(ap::LAMPION as items::Id, 1));
            }
        }
    }

    /// Chaque lampe revient ou elle etait, si la place est libre.
    fn rallumer(&mut self, cle: &str, place: Vec3) {
        for (p, b, m) in self.vie.eteintes.remove(cle).unwrap_or_default() {
            self.ouvrir_autour(p);
            if self.world.get(p).is_some_and(|x| x.0 == AIR) {
                self.world.set(p, b, m);
            }
        }
        let gens: Vec<u32> = self.mobs.iter().filter(|m| m.pos.distance(place) <= BOURG * 1.5 && m.hand.is_some_and(|s| s.id == ap::LAMPION as items::Id)).map(|m| m.id).collect();
        self.rentrer_chez_soi(&gens);
        self.dire_au_bourg(place, &dit("Les lampes se rallument. La soupe à la farine est chaude.", &[]));
    }

    // ------------------------------------------------------------------------------------------- le nouvel an

    fn aller_de_porte_en_porte(&mut self, v: &Village, cle: &str, place: Vec3) {
        if !self.alpes.fete.masques.contains_key(cle) {
            let gens = self.du_village(place, 5);
            let mut portes = Vec::new();
            for y in -8..=16 {
                for z in -48..=48 {
                    for x in -48..=48 {
                        let p = [v.site[0] + x, v.site[1] + y, v.site[2] + z];
                        if self.world.get(p).is_some_and(|(b, m)| blocks::shape(b) == blocks::Shape::Door && m & blocks::DOOR_UPPER == 0) {
                            portes.push(p);
                        }
                    }
                }
            }
            self.alpes.fete.masques.insert(cle.to_string(), Masques { gens, portes, ..Default::default() });
            self.dire_au_bourg(place, &dit("Des cloches dans la nuit… Les masques arrivent. Quand ils s'arrêtent chez vous, ouvrez la porte.", &[]));
        }
        let Some(mut m) = self.alpes.fete.masques.remove(cle) else { return };
        let tick = self.tick;
        if m.ici.is_none_or(|(_, fin)| tick >= fin) {
            m.faites.extend(m.ici.take().map(|x| x.0));
            // La porte suivante : celle d'un joueur d'abord, sinon la plus proche du groupe.
            let joueurs: Vec<Vec3> = self.presents().into_iter().map(|x| x.1).collect();
            let ou = m.gens.first().and_then(|id| self.mobs.iter().find(|x| x.id == *id)).map_or(place, |x| x.pos);
            let choix = m.portes.iter().copied().filter(|p| !m.faites.contains(p)).min_by(|a, b| {
                let note = |p: [i32; 3]| milieu(p).distance(ou) - if joueurs.iter().any(|j| j.distance(milieu(p)) < 7.0) { 1000.0 } else { 0.0 };
                note(*a).total_cmp(&note(*b))
            });
            match choix {
                Some(p) => m.ici = Some((p, tick + A_LA_PORTE + (milieu(p).distance(ou) * 12.0) as u64)),
                None => m.faites.clear(),
            }
        }
        if let Some((p, _)) = m.ici {
            let la = milieu(p);
            // Dehors, du cote de la place.
            let vers = Vec3::new(place.x - la.x, 0.0, place.z - la.z).normalize_or(Vec3::X);
            let cote = Vec3::new(-vers.z, 0.0, vers.x);
            let mut arrives = false;
            for (k, id) in m.gens.clone().into_iter().enumerate() {
                let but = la + vers * (2.6 + (k % 2) as f64) + cote * (k as f64 - 2.0) * 0.9;
                self.marche_vers(id, but, la);
                if let Some(x) = self.mobs.iter_mut().find(|x| x.id == id) {
                    x.head = Some(Stack::new(ap::MASQUE_FETE, 1));
                    x.hand = Some(Stack::new(ap::SONNAILLE, 1));
                    arrives |= x.pos.distance(la) < 6.0;
                }
            }
            if tick % 40 < 10 {
                self.sound(p, shared::proto::sound::NOTE + shared::fetes::CLOCHETTES, 5 + (tick / 40 % 3) as u8 * 4);
            }
            if arrives && tick % 200 < 10 {
                self.sound(p, shared::proto::sound::DOOR, 0);
                self.jouer_l_air(airs::NUIT, la + Vec3::Y, shared::fetes::CLOCHETTES);
            }
        }
        self.alpes.fete.masques.insert(cle.to_string(), m);
    }

    /// Un joueur ouvre une porte : si les masques sont devant, ils chantent, et laissent quelque chose.
    pub(crate) fn ouvrir_aux_masques(&mut self, id: u32, p: [i32; 3]) {
        let la = self.alpes.fete.masques.values().any(|m| m.ici.is_some_and(|(q, _)| milieu(q).distance(milieu(p)) < 3.0) && m.gens.iter().any(|g| self.mobs.iter().any(|x| x.id == *g && x.pos.distance(milieu(p)) < 8.0)));
        let Some(qui) = self.compte_de(id).filter(|_| la) else { return };
        let (ticket, jour) = (format!("{qui} masques"), self.jour_ici());
        if self.vie.cadeaux.insert(ticket, jour) == Some(jour) {
            return;
        }
        self.tell(id, &dit("« Une bonne année, longue vie, et tout ce que l'on souhaite ! » Trois cloches, une chanson, et ils repartent.", &[]), shared::proto::chat::INFO);
        for st in [Stack::new(ap::BISCOME, 3), Stack::new(ap::FRANC, 2), Stack::new(ap::MASQUE_FETE, 1)] {
            self.give(id, st);
        }
    }

    // ---------------------------------------------------------------------------------------- les cloches, l'hiver

    /// On sonne : pendant Chalandamarz, la neige de la place recule.
    pub(crate) fn sonner_l_hiver(&mut self, id: u32) {
        let Some(p) = self.clients.get(&id).map(|c| Vec3::from(c.pos)) else { return };
        let note = self.rng.range(8, 16) as u8;
        self.sound([p.x as i32, p.y as i32 + 1, p.z as i32], shared::proto::sound::NOTE + shared::fetes::CLOCHETTES, note);
        self.act(id, shared::proto::act::SWING);
        if self.fete(self.jour_ici()).is_none_or(|f| f.jeu != Jeu::Cloches) {
            return;
        }
        let Some((cle, place)) = self.ambiances.iter().find(|a| a.dim == self.dim && a.place.distance(p) < 26.0).map(|a| (a.cle.clone(), a.place)) else { return };
        let Some(mut pose) = self.vie.fetes.remove(&cle) else { return };
        let (mut fondues, mut reste) = (Vec::new(), 0);
        pose.blocs.retain(|(q, b, _)| {
            if *b != blocks::SNOW_LAYER || self.world.get(*q).is_none_or(|x| x.0 != blocks::SNOW_LAYER) {
                return true;
            }
            let pres = milieu(*q).distance(p) < 4.5;
            if pres { fondues.push(*q) } else { reste += 1 }
            !pres
        });
        self.vie.fetes.insert(cle, pose);
        for q in &fondues {
            self.world.set(*q, AIR, 0);
            self.broadcast(ServerMsg::Particles { kind: 74, pos: milieu(*q).to_array(), delta: [0.3, 0.1, 0.3], speed: 0.02, count: 4 }, None);
        }
        if fondues.is_empty() || reste > 0 {
            return;
        }
        // Le dernier flocon : l'hiver s'en va.
        self.set_weather(0, 24_000);
        self.dire_au_bourg(place, &dit("Le dernier flocon a fondu : l'hiver ramasse ses affaires et s'en va. Beau temps demain !", &[]));
        for (j, _) in self.presents().into_iter().filter(|x| x.1.distance(place) < 26.0) {
            self.give(j, Stack::new(ap::MERINGUES, 2));
            self.give(j, Stack::new(ap::FRANC, 3));
        }
    }

    // ---------------------------------------------------------------------------------------------- le bonhomme

    fn bruler_le_bonhomme(&mut self, cle: &str, place: Vec3) {
        // Ce qui reste de lui.
        let corps: Vec<shared::villages::Bloc> = self.vie.fetes.get(cle).map_or(vec![], |p| p.blocs.iter().filter(|b| matches!(b.1, blocks::SNOW_BLOCK) || shared::dyes::wool_color(b.1) == Some(15)).copied().collect());
        let corps: Vec<_> = corps.into_iter().filter(|b| self.world.get(b.0).is_some_and(|x| x.0 == b.1)).collect();
        let Some(neige) = corps.iter().filter(|b| b.1 == blocks::SNOW_BLOCK).max_by_key(|b| b.0[1]).map(|b| b.0) else { return };
        let tick = self.tick;
        let Some(&(pris, saute)) = self.alpes.fete.bonhommes.get(cle) else {
            let duree = 200 + self.rng.range(0, 2200) as u64;
            self.alpes.fete.bonhommes.insert(cle.to_string(), (tick, tick + duree));
            // Le feu prend aux quatre coins du bucher.
            let pied = [neige[0], neige[1] - shared::suisse::ouvrages::TETE, neige[2]];
            let feux: Vec<_> = [[2, 0], [-2, 0], [0, 2], [0, -2]].into_iter().map(|d| ([pied[0] + d[0], pied[1], pied[2] + d[1]], blocks::IRORI, 1)).collect();
            for f in feux {
                if self.poser_libre(f) {
                    if let Some(p) = self.vie.fetes.get_mut(cle) {
                        p.blocs.push(f);
                    }
                }
            }
            self.dire_au_bourg(place, &dit("Six heures sonnent : le bûcher est allumé. Reculez, il est plein de pétards.", &[]));
            return self.jouer_l_air(airs::GUILDES, place + Vec3::Y, shared::fetes::CUIVRE);
        };
        let tete = milieu(neige);
        for (kind, h, n) in [(2, 5.0, 40), (2, 3.0, 30), (1, 1.0, 6)] {
            self.broadcast(ServerMsg::Particles { kind, pos: (tete - Vec3::Y * h).to_array(), delta: [1.2, 0.9, 1.2], speed: 0.02, count: n }, None);
        }
        if tick < saute {
            return;
        }
        for b in &corps {
            self.world.set(b.0, AIR, 0);
        }
        self.sound(neige, shared::proto::sound::EXPLOSION, 0);
        for k in 0..6 {
            let a = k as f64;
            self.fusee(tete + Vec3::new(a.cos() * 2.0, 1.0, a.sin() * 2.0), &[14, 4, 1, 0]);
        }
        let secondes = (saute - pris) / 20;
        let beau = secondes < 45;
        self.set_weather(if beau { 0 } else { 1 }, if beau { 48_000 } else { 9000 });
        self.dire_au_bourg(place, &dit(if beau { "BOUM ! La tête a sauté en {} secondes : la saison sera belle." } else { "BOUM ! La tête a tenu {} secondes : la saison sera grise. Gardez votre pèlerine." }, &[&secondes.to_string()]));
    }

    // ------------------------------------------------------------------------------------------------ le troupeau

    fn promener_le_troupeau(&mut self, cle: &str, place: Vec3, t: f64, monte: bool) {
        let cap = (shared::util::hash(place.x as i32, 0xCA9, place.z as i32, 1) % 628) as f64 / 100.0;
        // Ou en est la reine : un bloc et demi toutes les vingt ticks ; a la desalpe, on fait le chemin a l'envers.
        let long = (MARCHE.end - MARCHE.start) * 0.055;
        let fait = (t - MARCHE.start) * 0.055;
        let ou = move |retard: f64| route(place, cap, if monte { (fait - retard).max(0.0) } else { (long - fait + retard).min(long) });
        if !self.alpes.fete.troupeaux.contains_key(cle) {
            // Celles d'une partie d'avant, restees dans le monde.
            let restes: Vec<u32> = self.mobs.iter().filter(|m| m.tags.iter().any(|t| t == CORTEGE) && m.pos.distance(place) < 160.0).map(|m| m.id).collect();
            self.fin_du_cortege(&restes);
            let mut l = Vec::new();
            for (k, e) in [betes::VACHE_D_HERENS, betes::VACHE_BRUNE, betes::VACHE_TACHETEE, betes::VACHE_BRUNE, betes::VACHE_BRUNE, betes::CHEVRE_COL_NOIR, betes::CHEVRE_COL_NOIR].into_iter().enumerate() {
                let la = ou(2.5 + k as f64 * 2.4);
                self.ouvrir_autour([la.x as i32, la.y as i32, la.z as i32]);
                let la = self.se_tenir(Vec3::new(la.x, self.world.column_find(la.x.floor() as i32, la.z.floor() as i32, |b, m| blocks::solid(b, m)).map_or(la.y, |h| h as f64 + 1.0), la.z));
                let id = self.next_drop;
                self.spawn_mob(e, la, 0.0, mk::max_hp(e));
                if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                    m.tags.push(CORTEGE.to_string());
                    m.head = Some(Stack::new(ap::SONNAILLE, 1));
                }
                l.push(id);
            }
            self.alpes.fete.troupeaux.insert(cle.to_string(), l);
            self.dire_au_bourg(place, &dit(if monte { "Les cloches ! Le troupeau fait le tour de la place, la reine devant, puis il monte." } else { "Les cloches ! Le troupeau redescend de l'alpage, fleuri, la reine devant." }, &[]));
        }
        let betes = self.alpes.fete.troupeaux.get(cle).cloned().unwrap_or_default();
        // Un berger ouvre la marche.
        if let Some(b) = self.du_village(place, 1).first().copied() {
            self.marche_vers(b, ou(0.0), ou(-3.0));
        }
        let mut reine = None;
        for (k, id) in betes.iter().enumerate() {
            let but = ou(2.5 + k as f64 * 2.4);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == *id && m.hp > 0.0) {
                let loin = (m.pos.x - but.x).hypot(m.pos.z - but.z);
                self.alpes.fete.buts.insert(*id, (but, Vec3::new((loin / 3.0).clamp(0.6, 1.5), 0.0, 0.0)));
                reine = reine.or(Some(m.pos));
                let p = m.pos;
                self.broadcast(ServerMsg::Particles { kind: 13, pos: [p.x, p.y + 1.2, p.z], delta: [0.3, 0.2, 0.3], speed: 0.01, count: 1 }, None);
            }
        }
        let Some(r) = reine else { return };
        if self.tick % 60 < 10 {
            self.sound([r.x as i32, r.y as i32, r.z as i32], shared::proto::sound::NOTE + shared::fetes::CLOCHETTES, 6);
        }
        // Qui est encore la au bout du chemin partage le fromage.
        if t > MARCHE.end - 400.0 {
            for (id, p) in self.presents().into_iter().filter(|x| x.1.distance(r) < 14.0) {
                let _ = p;
                let (Some(qui), jour) = (self.compte_de(id), self.jour_ici()) else { continue };
                if self.vie.cadeaux.insert(format!("{qui} troupeau"), jour) != Some(jour) {
                    self.tell(id, &dit("Vous avez marché avec le troupeau : une part de fromage vous revient.", &[]), shared::proto::chat::INFO);
                    self.give(id, Stack::new(ap::ALPAGE_VIEILLE, 1));
                }
            }
        }
    }

    /// Le but de chaque bete du cortege, a chaque tick, avant que les creatures ne bougent.
    pub(crate) fn mener_les_corteges(&mut self) {
        if self.alpes.fete.troupeaux.is_empty() {
            return;
        }
        let ids: Vec<u32> = self.alpes.fete.troupeaux.values().flatten().copied().collect();
        for m in self.mobs.iter_mut().filter(|m| ids.contains(&m.id) && m.leash.to.is_none() && m.panic <= 0.0) {
            m.leash.toward = self.alpes.fete.buts.get(&m.id).map(|(but, allure)| (*but, allure.x));
        }
    }

    fn fin_du_cortege(&mut self, l: &[u32]) {
        for id in l {
            self.alpes.fete.buts.remove(id);
            self.mobs.retain(|m| m.id != *id);
            self.broadcast(ServerMsg::MobRemove { id: *id }, None);
        }
        // Le berger rentre aussi.
        let betes: HashSet<u32> = self.alpes.fete.troupeaux.values().flatten().copied().collect();
        let mobs = &self.mobs;
        self.alpes.fete.buts.retain(|id, _| betes.contains(id) || mobs.iter().any(|m| m.id == *id && (m.head.is_some() || m.hand.is_some())));
    }

    // ------------------------------------------------------------------------------------- les feux du premier aout

    fn feux_sur_les_hauteurs(&mut self, v: &Village, cle: &str, place: Vec3, couleurs: &[u8], t: f64) {
        let Some(pose) = self.vie.fetes.get(cle) else { return };
        // Pas encore allumes : dans chaque direction, le point le plus haut que l'on voie de la place.
        if !pose.blocs.iter().any(|b| b.1 == blocks::IRORI) {
            let mut hauts: Vec<[i32; 3]> = (0..8).filter_map(|k| {
                let a = k as f64 / 8.0 * std::f64::consts::TAU;
                (4..=14).filter_map(|r| {
                    let d = r as f64 * 7.0;
                    let (x, z) = (v.site[0] + (a.cos() * d) as i32, v.site[2] + (a.sin() * d) as i32);
                    self.ouvrir_autour([x, v.site[1], z]);
                    let y = self.world.column_find(x, z, |b, _| b != AIR && !items::replaceable(b))?;
                    let sol = self.world.get([x, y, z])?.0;
                    (sol != blocks::WATER && !shared::woods::is_leaves(sol) && blocks::shape(sol) == blocks::Shape::Cube).then_some([x, y + 1, z])
                }).max_by_key(|p| p[1])
            }).collect();
            hauts.sort_by_key(|p| std::cmp::Reverse(p[1]));
            hauts.truncate(5);
            let mut poses = Vec::new();
            for p in hauts {
                for (d, b, m) in [([1, 0, 0], ap::RONDINS, 0), ([-1, 0, 0], ap::RONDINS, 0), ([0, 0, 1], ap::RONDINS, 0), ([0, 0, -1], ap::RONDINS, 0), ([0, 0, 0], ap::RONDINS, 0), ([0, 1, 0], blocks::IRORI, 1)] {
                    let q = ([p[0] + d[0], p[1] + d[1], p[2] + d[2]], b, m);
                    if self.poser_libre(q) {
                        poses.push(q);
                    }
                }
            }
            if let Some(p) = self.vie.fetes.get_mut(cle) {
                p.blocs.extend(poses);
            }
            self.dire_au_bourg(place, &dit("Un feu, là-haut. Puis un autre. Les hauteurs se répondent d'une montagne à l'autre.", &[]));
        }
        if t < 16_000.0 && self.tick % 40 < 10 {
            let (dx, dz) = (self.rng.range(-14, 15), self.rng.range(-14, 15));
            let haut = self.world.column_find(v.site[0] + dx, v.site[2] + dz, |b, _| b != AIR).unwrap_or(v.site[1]);
            self.fusee(Vec3::new(v.site[0] as f64 + dx as f64, haut as f64 + 1.2, v.site[2] as f64 + dz as f64), couleurs);
        }
    }
}

/// Une lampe du village, que l'on peut eteindre : ce qui eclaire sans etre un feu ni une machine.
fn lampe(b: blocks::B) -> bool {
    matches!(b, ap::LUSTRE | ap::REVERBERE | ap::LAMPE_PETROLE | ap::PLAFONNIER | ap::LAMPE_TEMPETE | ap::LANTERNE_NEIGE | blocks::TORCH | blocks::LANTERN | blocks::COPPER_TORCH)
}
