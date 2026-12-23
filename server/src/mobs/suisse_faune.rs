//! Les betes sauvages et les chiens de la Suisse (lots B6 a B10 de son plan) : ou elles naissent, et ce qu'elles font
//! de plus que leur caractere (`shared::suisse::faune`).
//!
//! - Ou elles naissent : la ferme (`suisse_ferme`), les chiens, les sauvages de chaque contree ; l'okami, le kitsune
//!   et l'usagi du Japon y vivent aussi ; le castor des USA dans les lacs et les rivieres.
//! - La marmotte siffle quand un aigle, un gypaete ou un monstre approche, et detale ; un joueur qui vient debout la
//!   fait se dresser et siffler. L'ecouter suffit.
//! - Le cassenoix cache des graines d'arole sous l'herbe des bois froids ; une cache sur quatre est oubliee, et c'est
//!   un plant d'arole qui pousse.
//! - La vipere previent, la tete levee ; qui reste trop pres est mordu, et empoisonne.
//! - B7 : une seule harde de bouquetins, au plus haut d'un massif perdu (`shared::suisse::faune::harde`). Ailleurs,
//!   aucun bouquetin ne nait. Trois bouquetins eleves (nourris de la main) et relaches dans un massif, et il s'y
//!   repeuple pour tous les joueurs ; le monde le garde (`World::extra`). Dans le parc, rien ne se chasse ni ne se
//!   coupe (`pays::Vivant::parc`).
//! - B6 : le saint-bernard apprivoise (d'un os, comme l'okami) court a qui est enseveli sous la neige, le degage et le
//!   rechauffe ; le bouvier apprivoise ramene a son maitre les vaches qui s'en sont eloignees.
use super::amerique::Naissance;
use super::*;
use shared::gen::Pays;
use shared::suisse::betes::{BOUVIER, SAINT_BERNARD, VACHE_BRUNE, VACHE_D_HERENS, VACHE_TACHETEE};
use shared::suisse::contrees::*;
use shared::suisse::faune::*;
use shared::usa::faune::geste;

/// La cle de `World::extra` des massifs ou les bouquetins sont revenus.
const BOUQUETINS: u8 = 210;
/// Tant de bouquetins eleves relaches dans un massif l'y ramenent.
pub(crate) const LACHER: usize = 3;
/// La harde : deux adultes et trois cabris.
const HARDE: (usize, usize) = (2, 3);
/// Ce que disent le parc et le saint-bernard.
pub(crate) const PARC: &str = "Vous êtes dans le parc : rien ne s'y chasse ni ne s'y coupe";
const TROUVE: &str = "Le saint-bernard vous a retrouvé sous la neige, et vous réchauffe";

type Joueur = (u32, Vec3, Option<shared::items::Id>, bool);

/// Les betes d'une contree de Suisse : la ferme, les chiens, les sauvages.
pub(crate) fn betes_de(p: Pays) -> Vec<Naissance> {
    [super::suisse_ferme::betes_de(p), chiens_de(p), sauvages_de(p)].concat()
}

/// Les chiens, rares, la ou il y a des betes a garder.
fn chiens_de(p: Pays) -> Vec<Naissance> {
    match p {
        ALPAGE | VALLEE_GLACIAIRE | HAUTE_VALLEE_LACS => vec![(SAINT_BERNARD, 1, 1, 1), (BOUVIER, 1, 1, 1)],
        COLLINES_CULTIVEES | EMMENTAL | PATURAGE_BOISE | PRES_NARCISSES => vec![(BOUVIER, 2, 1, 1)],
        _ => vec![],
    }
}

/// Les betes sauvages d'une contree.
pub(crate) fn sauvages_de(p: Pays) -> Vec<Naissance> {
    let (okami, kitsune, usagi) = (mk::OKAMI, mk::KITSUNE, mk::USAGI);
    // Les bois du Plateau et du Jura, puis ceux de la montagne.
    let feuillus = vec![(CHEVREUIL, 12, 2, 3), (SANGLIER, 8, 2, 4), (ECUREUIL, 8, 1, 2), (BLAIREAU, 5, 1, 1), (SALAMANDRE, 5, 1, 2), (kitsune, 5, 1, 2), (CERF_ELAPHE, 6, 2, 4), (LYNX, 1, 1, 1), (okami, 1, 2, 3)];
    let sapins = vec![(CERF_ELAPHE, 10, 2, 5), (CHEVREUIL, 10, 2, 3), (ECUREUIL, 8, 1, 2), (GRAND_TETRAS, 5, 1, 2), (CASSENOIX, 4, 1, 2), (LYNX, 2, 1, 1), (OURS_BRUN, 1, 1, 1), (kitsune, 4, 1, 2), (okami, 3, 2, 4), (SANGLIER, 4, 2, 3), (BLAIREAU, 3, 1, 1), (SALAMANDRE, 3, 1, 2)];
    let haute = vec![(MARMOTTE, 12, 3, 6), (CHAMOIS, 6, 2, 4), (LIEVRE_VARIABLE, 6, 1, 2), (HERMINE, 3, 1, 1), (LAGOPEDE, 5, 2, 4), (BOUQUETIN, 4, 2, 5)];
    let plaine = vec![(CHEVREUIL, 8, 1, 3), (kitsune, 4, 1, 2), (usagi, 5, 1, 3), (SANGLIER, 3, 2, 3), (BLAIREAU, 2, 1, 1)];
    match p {
        GRAND_GLACIER => vec![(LAGOPEDE, 3, 1, 2)],
        CIMES => vec![(BOUQUETIN, 8, 2, 5), (CHAMOIS, 4, 2, 3), (LAGOPEDE, 6, 2, 4)],
        EBOULIS => vec![(BOUQUETIN, 10, 2, 5), (CHAMOIS, 8, 2, 4), (MARMOTTE, 10, 3, 5), (HERMINE, 4, 1, 1), (LAGOPEDE, 5, 2, 3)],
        ALPAGE => vec![(MARMOTTE, 14, 3, 6), (CHAMOIS, 4, 2, 3), (LIEVRE_VARIABLE, 6, 1, 2), (HERMINE, 3, 1, 1), (VIPERE, 2, 1, 1)],
        LANDE_RHODODENDRONS => vec![(MARMOTTE, 8, 3, 5), (LIEVRE_VARIABLE, 8, 1, 2), (LAGOPEDE, 6, 2, 4), (GRAND_TETRAS, 4, 1, 2), (CHAMOIS, 6, 2, 3), (HERMINE, 3, 1, 1)],
        VALLEE_GLACIAIRE | HAUTE_VALLEE_LACS | VALLEE_GRANIT => vec![(CHAMOIS, 6, 2, 4), (MARMOTTE, 8, 3, 5), (BOUQUETIN, 4, 2, 4), (LIEVRE_VARIABLE, 4, 1, 2)],
        CRETES_CALCAIRES | FALAISES_BLANCHES => vec![(CHAMOIS, 10, 2, 4), (BOUQUETIN, 4, 2, 4), (VIPERE, 3, 1, 1), (LYNX, 2, 1, 1)],
        PESSIERE | SAPINS_EPICEAS | CRETES_SAPINS => sapins,
        AROLES | MELEZIN => vec![(CASSENOIX, 10, 1, 3), (ECUREUIL, 6, 1, 2), (CERF_ELAPHE, 8, 2, 4), (CHAMOIS, 4, 2, 3), (GRAND_TETRAS, 6, 1, 2), (LYNX, 2, 1, 1), (OURS_BRUN, 1, 1, 1), (okami, 2, 2, 3), (LIEVRE_VARIABLE, 3, 1, 2)],
        HETRAIE | CHATAIGNERAIE | PATURAGE_BOISE | COMBE => feuillus,
        PINEDE_CLAIRE => vec![(CHEVREUIL, 6, 1, 3), (SANGLIER, 4, 2, 3), (VIPERE, 4, 1, 1), (ECUREUIL, 6, 1, 2), (kitsune, 3, 1, 2)],
        STEPPE_ROCHEUSE | VIGNES_MURS | COTEAU_VIGNES => vec![(VIPERE, 6, 1, 1), (usagi, 6, 1, 2), (kitsune, 4, 1, 1), (CHEVREUIL, 3, 1, 2)],
        RIVE_ROSEAUX | TOURBIERE | MARAIS_ALTITUDE => vec![(CHEVREUIL, 4, 1, 2), (SALAMANDRE, 4, 1, 2), (kitsune, 2, 1, 1)],
        GRAND_LAC | LAC_FALAISES | LAC_DU_SUD => vec![],
        p if p.is_ocean() => vec![],
        p if p.temperature() < 0.1 => haute,
        p if p.temperature() < 0.45 => sapins,
        _ => plaine,
    }
}

/// Celles de l'eau : les nageuses, puis les poissons.
pub(crate) fn eaux_de(p: Pays) -> (Vec<Naissance>, Vec<Naissance>) {
    let castor = shared::usa::betes::CASTOR;
    match p {
        GRAND_LAC | LAC_FALAISES | LAC_DU_SUD | HAUTE_VALLEE_LACS => (vec![(CYGNE, 8, 1, 2), (GREBE, 8, 1, 2), (ECREVISSE, 6, 1, 3), (castor, 3, 1, 2)], vec![(FERA, 12, 3, 6), (OMBLE, 8, 2, 4), (BROCHET, 5, 1, 1), (TRUITE, 4, 1, 2)]),
        RIVE_ROSEAUX | TOURBIERE | MARAIS_ALTITUDE => (vec![(GREBE, 10, 1, 2), (CYGNE, 6, 1, 2), (castor, 6, 1, 2), (ECREVISSE, 4, 1, 2)], vec![(BROCHET, 8, 1, 2), (TRUITE, 4, 1, 2)]),
        p if p.temperature() < 0.3 => (vec![(ECREVISSE, 3, 1, 2), (castor, 2, 1, 1)], vec![(TRUITE, 12, 1, 3), (OMBLE, 5, 1, 2)]),
        _ => (vec![(castor, 8, 1, 3), (ECREVISSE, 6, 1, 2)], vec![(TRUITE, 10, 1, 3), (BROCHET, 4, 1, 1)]),
    }
}

/// Celles de l'air, le jour : l'espece, la part des essais ou elle vient, son groupe, sa hauteur. La nuit, aucune.
pub(crate) fn volantes_de(p: Pays, jour: bool) -> Vec<(shared::mobs::Espece, f64, i32, f64)> {
    if !jour || p.is_ocean() {
        return Vec::new();
    }
    let mut v = Vec::new();
    if matches!(p, CIMES | EBOULIS | ALPAGE | LANDE_RHODODENDRONS | VALLEE_GLACIAIRE | CRETES_CALCAIRES | GRAND_GLACIER) {
        v.push((AIGLE_ROYAL, 0.03, 1, 22.0));
    }
    if matches!(p, CIMES | EBOULIS | VALLEE_GLACIAIRE | STEPPE_ROCHEUSE | VALLEE_GRANIT) {
        v.push((GYPAETE, 0.02, 1, 30.0));
    }
    if matches!(p, ALPAGE | STEPPE_ROCHEUSE | PRES_NARCISSES | LANDE_RHODODENDRONS | CRETES_CALCAIRES | VIGNES_MURS) {
        v.push((APOLLON, 0.5, 4, 1.5));
    }
    if matches!(p, PLAINE_FLEUVE | RIVE_ROSEAUX | COLLINES_CULTIVEES | PLAINE_NOIRE | PLAINE_DU_SUD) {
        v.push((CIGOGNE, 0.04, 2, 18.0));
    }
    v
}

fn plat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}

/// Une vache que le bouvier ramene.
fn vache(e: shared::mobs::Espece) -> bool {
    matches!(e, VACHE_BRUNE | VACHE_TACHETEE | VACHE_D_HERENS | mk::COW | shared::usa::betes::VACHE)
}

impl Server {
    fn massif_repeuple(&self, m: (i32, i32)) -> bool {
        let h = harde(self.world.graine());
        m == massif(h[0], h[2]) || self.world.extra.iter().any(|x| x.0 == BOUQUETINS && crate::world::unpack_inhabited(x.1).0 == m)
    }

    /// Aucun bouquetin ne nait ici : la harde est ailleurs, et personne n'en a relache.
    pub(crate) fn sans_bouquetins(&self, p: Vec3) -> bool {
        !self.massif_repeuple(massif(p.x.floor() as i32, p.z.floor() as i32))
    }

    /// Cette espece ne nait pas ici, pour un temps.
    pub(crate) fn partie_suisse(&self, e: shared::mobs::Espece, p: Vec3) -> bool {
        e == BOUQUETIN && self.sans_bouquetins(p)
    }

    /// Ce point est-il dans le parc ?
    pub(crate) fn parc_suisse(&self, p: Vec3) -> bool {
        dans_le_parc(self.world.graine(), p.x.floor() as i32, p.z.floor() as i32)
    }

    /// Toutes les dix secondes : la harde, au sommet, quand un joueur s'en approche ; les bouquetins relaches.
    pub(crate) fn suivi_suisse(&mut self) {
        if !self.tick.is_multiple_of(200) {
            return;
        }
        self.la_harde();
        let mut par_massif: std::collections::HashMap<(i32, i32), usize> = Default::default();
        for m in self.mobs.iter().filter(|m| m.skin == BOUQUETIN && m.pet.kept && m.age >= 0.0 && m.hp > 0.0 && m.leash.head.is_none()) {
            *par_massif.entry(massif(m.pos.x.floor() as i32, m.pos.z.floor() as i32)).or_default() += 1;
        }
        for (r, n) in par_massif {
            if n < LACHER || self.massif_repeuple(r) {
                continue;
            }
            self.world.extra.push((BOUQUETINS, crate::world::pack_inhabited(r, 1)));
            let la: Vec<u32> = self.clients.iter().filter(|(_, c)| c.ready && c.dim == self.dim && massif(c.pos[0].floor() as i32, c.pos[2].floor() as i32) == r).map(|(id, _)| *id).collect();
            for id in la {
                self.info(id, "Les bouquetins sont de retour dans ce massif");
            }
        }
    }

    /// La harde nait au sommet quand un joueur arrive a cent blocs, s'il n'en reste aucun.
    fn la_harde(&mut self) {
        let h = harde(self.world.graine());
        let sommet = Vec3::new(h[0] as f64 + 0.5, h[1] as f64, h[2] as f64 + 0.5);
        let pres = self.clients.values().any(|c| c.ready && !c.dead && c.dim == self.dim && plat(Vec3::from(c.pos) - sommet).length() < 100.0);
        if !pres || self.mobs.iter().any(|m| m.skin == BOUQUETIN && m.hp > 0.0 && plat(m.pos - sommet).length() < 96.0) {
            return;
        }
        let (adultes, cabris) = HARDE;
        for k in 0..adultes + cabris {
            let a = k as f64 * 2.4;
            let (x, z) = ((sommet.x + a.sin() * 2.5).floor() as i32, (sommet.z + a.cos() * 2.5).floor() as i32);
            let Some(top) = self.top_solid(x, z) else { continue };
            let pos = Vec3::new(x as f64 + 0.5, top as f64 + 1.0, z as f64 + 0.5);
            let age = if k < adultes { 0.0 } else { -1200.0 };
            self.spawn_mob(BOUQUETIN, pos, age, mk::max_hp(BOUQUETIN));
        }
    }

    /// Ce joueur a-t-il la tete dans la neige (un bloc de neige, de la neige en couches) ? L'avalanche s'en sert
    /// aussi.
    pub(crate) fn enseveli(&self, id: u32) -> bool {
        let Some(c) = self.clients.get(&id).filter(|c| !c.dead) else { return false };
        let t = c.eye();
        let q = [t.x.floor() as i32, t.y.floor() as i32, t.z.floor() as i32];
        self.world.get(q).is_some_and(|(b, _)| matches!(b, SNOW_BLOCK | SNOW_LAYER | SNOW))
    }

    /// Le saint-bernard degage ce joueur et le rechauffe.
    pub(crate) fn deterrer(&mut self, id: u32) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        let p = Vec3::from(c.pos);
        c.frozen = 0;
        c.stats_dirty = true;
        let o = [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32];
        for y in 0..3 {
            let q = [o[0], o[1] + y, o[2]];
            if self.world.get(q).is_some_and(|(b, _)| matches!(b, SNOW_BLOCK | SNOW_LAYER | SNOW)) {
                self.world.set(q, AIR, 0);
            }
        }
        self.give_effect(id, shared::effects::Effect::new(shared::effects::REGENERATION, 1, 200));
        self.info(id, TROUVE);
    }

    /// Le bouvier pousse cette vache vers `vers`.
    pub(crate) fn ramener_vache(&mut self, vache: u32, vers: Vec3) {
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == vache) else { return };
        let dir = plat(vers - m.pos).normalize_or_zero();
        m.panic = 0.6;
        m.flee_from = m.pos - dir * 4.0;
    }

    /// Le cassenoix cache une graine d'arole sous l'herbe ; oubliee, elle germe.
    pub(crate) fn cache_du_cassenoix(&mut self, at: [i32; 3], oubliee: bool) -> bool {
        let sol = [at[0], at[1] - 1, at[2]];
        let terre = self.world.get(sol).is_some_and(|(b, _)| matches!(b, GRASS | DIRT | FUYODO | ARETSUCHI));
        if !oubliee || !terre || self.world.get(at).is_none_or(|(b, _)| b != AIR) {
            return false;
        }
        self.world.set(at, shared::woods::sapling(shared::woods::AROLE), 0);
        true
    }
}

impl crate::tour::Tour<'_> {
    /// Ce que fait une bete de Suisse de plus que son caractere. Rien : elle fait comme les autres.
    pub(super) fn faune_suisse(&mut self, m: &mut Mob, players: &[Joueur], voisines: &faune::Voisines, speed: f64, paths: &mut u32, acts: &mut Vec<Act>) -> Option<(Vec3, Option<Vec3>)> {
        match m.skin {
            MARMOTTE => self.marmotte(m, players, voisines),
            VIPERE => self.vipere(m, players, acts),
            CASSENOIX => {
                if m.am.faune.repos <= 0 && m.on_ground && m.age >= 0.0 && m.panic <= 0.0 {
                    m.am.faune.repos = self.rng.range(1200, 3600);
                    let at = cell(m.pos);
                    let pays = shared::gen::pays_at(self.srv.world.graine(), at[0], at[2]);
                    if pays.temperature() < 0.45 {
                        let oubliee = self.rng.range(0, 4) == 0;
                        self.plus(move |s| {
                            s.cache_du_cassenoix(at, oubliee);
                        });
                    }
                }
                None
            }
            SAINT_BERNARD => self.saint_bernard(m, players, speed, paths),
            BOUVIER => self.bouvier(m, voisines, speed, paths),
            _ => None,
        }
    }

    /// La marmotte : un aigle, un gypaete ou un monstre, et elle siffle et detale ; un joueur debout, et elle se dresse
    /// pour siffler.
    fn marmotte(&mut self, m: &mut Mob, players: &[Joueur], voisines: &faune::Voisines) -> Option<(Vec3, Option<Vec3>)> {
        let danger = voisines.iter().filter(|v| v.0 != m.id && (matches!(v.1, AIGLE_ROYAL | GYPAETE) || mk::hostile(v.1)) && v.2.distance(m.pos) < 20.0).min_by(|a, b| a.2.distance(m.pos).total_cmp(&b.2.distance(m.pos))).map(|v| v.2);
        let son = |s: &mut Self, m: &mut Mob| {
            if m.am.faune.repos <= 0 {
                s.sound(cell(m.pos), shared::proto::sound::BETE, shared::proto::sound::BETE_SIFFLE);
                m.am.faune.repos = 100;
            }
        };
        if let Some(d) = danger {
            son(self, m);
            (m.am.faune.geste, m.am.faune.reste) = (geste::DRESSE, 10);
            m.panic = 2.0;
            m.flee_from = d;
            return None;
        }
        let p = self.pres(m, players).filter(|p| p.2 < 13.0 && p.2 > 6.0 && !p.3 && !self.accroupi(p.0))?;
        son(self, m);
        (m.am.faune.geste, m.am.faune.reste) = (geste::DRESSE, 20);
        Some((Vec3::ZERO, Some(plat(p.1 - m.pos).normalize_or_zero())))
    }

    /// La vipere previent, la tete levee ; qui reste trop pres est mordu.
    fn vipere(&mut self, m: &mut Mob, players: &[Joueur], acts: &mut Vec<Act>) -> Option<(Vec3, Option<Vec3>)> {
        let (id, p, d, _) = self.pres(m, players).filter(|p| p.2 < 4.0 && !p.3 && (p.1.y - m.pos.y).abs() < 3.0 && !m.pet.kept)?;
        if m.am.faune.geste != geste::QUEUE {
            m.am.faune.garde = 0;
        }
        (m.am.faune.geste, m.am.faune.reste, m.panic) = (geste::QUEUE, 10, 0.0);
        m.am.faune.garde += 1;
        if d < 1.8 && m.am.faune.garde > 30 && m.am.faune.coup <= 0 && self.srv.rules.difficulty != shared::rules::PEACEFUL && self.mord(m, id, p, acts) {
            m.am.faune.coup = 60;
            self.plus(move |s| s.give_effect(id, shared::effects::Effect::new(shared::effects::POISON, 0, 100)));
        }
        Some((Vec3::ZERO, Some(plat(p - m.pos).normalize_or_zero())))
    }

    /// Le saint-bernard apprivoise, debout : il court a qui est enseveli, le degage et le rechauffe.
    fn saint_bernard(&mut self, m: &mut Mob, players: &[Joueur], speed: f64, paths: &mut u32) -> Option<(Vec3, Option<Vec3>)> {
        if m.pet.owner.is_none() || m.pet.sitting {
            return None;
        }
        let (id, p) = players.iter().filter(|p| p.1.distance(m.pos) < 48.0 && self.enseveli(p.0)).min_by(|a, b| a.1.distance(m.pos).total_cmp(&b.1.distance(m.pos))).map(|p| (p.0, p.1))?;
        m.am.faune.mene = 20;
        let dir = plat(p - m.pos).normalize_or_zero();
        if plat(p - m.pos).length() < m.dims().0 + 1.6 {
            if m.am.faune.repos <= 0 {
                m.am.faune.repos = 20;
                self.plus(move |s| s.deterrer(id));
            }
            return Some((Vec3::ZERO, Some(dir)));
        }
        let w = steer(&self.srv.world, m, p, speed * mk::pace(1.6), self.srv.rules.difficulty, &mut self.rng, paths);
        Some((w, Some(dir)))
    }

    /// Le bouvier apprivoise, debout : il passe derriere la vache la plus proche qui s'est eloignee de son maitre, et
    /// la pousse vers lui.
    fn bouvier(&mut self, m: &mut Mob, voisines: &faune::Voisines, speed: f64, paths: &mut u32) -> Option<(Vec3, Option<Vec3>)> {
        if m.pet.sitting {
            return None;
        }
        let cle = m.pet.owner.clone()?;
        let maitre = self.srv.clients.values().find(|c| c.ready && !c.dead && c.dim == self.srv.dim && compagnons::owner_key(&c.account) == cle).map(|c| Vec3::from(c.pos))?;
        let (vid, v) = voisines.iter().filter(|v| vache(v.1) && !v.3 && plat(v.2 - maitre).length() > 12.0 && plat(v.2 - maitre).length() < 96.0 && v.2.distance(m.pos) < 64.0).min_by(|a, b| a.2.distance(m.pos).total_cmp(&b.2.distance(m.pos))).map(|v| (v.0, v.2))?;
        m.am.faune.mene = 20;
        let derriere = v + plat(v - maitre).normalize_or_zero() * 2.2;
        let dir = plat(v - m.pos).normalize_or_zero();
        if plat(derriere - m.pos).length() < 1.6 || (plat(v - m.pos).length() < 2.6 && plat(m.pos - maitre).length() > plat(v - maitre).length()) {
            if m.am.faune.repos <= 0 {
                m.am.faune.repos = 8;
                self.plus(move |s| s.ramener_vache(vid, maitre));
            }
            return Some((dir * speed * 0.6, Some(dir)));
        }
        // Il fait le tour de la vache sans la pousser vers le loin.
        let but = if plat(m.pos - maitre).length() < plat(v - maitre).length() {
            let cote = Vec3::new(-(v - maitre).z, 0.0, (v - maitre).x).normalize_or_zero();
            v + cote * 3.0 + plat(v - maitre).normalize_or_zero()
        } else {
            derriere
        };
        let w = steer(&self.srv.world, m, but, speed * mk::pace(1.5), self.srv.rules.difficulty, &mut self.rng, paths);
        Some((w, Some(plat(but - m.pos).normalize_or_zero())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Client, Server};
    use shared::items::Stack;
    use shared::terre::SUISSE;
    use std::sync::mpsc;

    /// Un pre de Suisse dans le ciel, a cet endroit.
    fn pre(o: [i32; 2]) -> (Server, Vec3) {
        let mut srv = Server::new(7, None);
        srv.enter(SUISSE);
        for (x, z) in (-30..=30).flat_map(|a| (-30..=30).map(move |b| (o[0] + a, o[1] + b))) {
            srv.world.ensure((x >> 4, z >> 4));
            srv.world.set([x, 300, z], GRASS, 0);
            for y in 301..=310 {
                srv.world.set([x, y, z], AIR, 0);
            }
        }
        srv.world.updates.clear();
        srv.time = 0.25;
        (srv, Vec3::new(o[0] as f64 + 0.5, 301.0, o[1] as f64 + 0.5))
    }

    fn joueur(srv: &mut Server, id: u32, pos: Vec3, tient: Option<shared::items::Id>) -> mpsc::Receiver<shared::proto::ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, pos.to_array());
        (c.ready, c.dim, c.sel) = (true, srv.dim, 0);
        c.account = [id as u8; 16];
        c.inv[0] = tient.map(|i| Stack::new(i, 16));
        srv.clients.insert(id, c);
        rx
    }

    fn nait(srv: &mut Server, e: shared::mobs::Espece, pos: Vec3) -> u32 {
        srv.spawn_mob(e, pos, 0.0, mk::max_hp(e));
        srv.mobs.last().unwrap().id
    }

    fn mob(srv: &mut Server, id: u32) -> &mut Mob {
        srv.mobs.iter_mut().find(|m| m.id == id).unwrap()
    }

    /// Ce que le joueur a recu comme messages d'information.
    fn infos(rx: &mpsc::Receiver<shared::proto::ServerMsg>) -> Vec<String> {
        rx.try_iter().filter_map(|m| if let shared::proto::ServerMsg::Info { text } = m { Some(text) } else { None }).collect()
    }

    /// B8 a B10 : chaque contree a ses sauvages, toutes de Suisse ou du Japon (et le castor des USA dans l'eau) ; la
    /// ferme et les chiens y sont aussi ; ni bete ni oiseau sur les lacs.
    #[test]
    fn ou_naissent_les_sauvages() {
        let v = crate::pays::vivant(SUISSE).unwrap();
        let de_suisse = |e: shared::mobs::Espece| shared::betes::de(SUISSE).any(|x| x == e);
        let (mut vues, mut tristes) = (std::collections::HashSet::new(), Vec::new());
        for c in shared::suisse::CONTREES {
            let p = Pays::Autre(c.numero);
            let l = (v.betes)(p);
            assert_eq!(l, betes_de(p));
            for n in &l {
                assert!(de_suisse(n.0) || shared::betes::fiche(n.0).is_none(), "{} en {}", mk::label(n.0), c.mot);
                assert!(n.1 > 0 && n.2 >= 1 && n.2 <= n.3);
            }
            let (nage, poissons) = (v.eaux)(p);
            assert!(poissons.iter().all(|n| shared::usa::faune::poisson(n.0)) && nage.iter().all(|n| shared::usa::faune::nageuse(n.0)));
            for jour in [true, false] {
                assert!((v.volantes)(p, jour).iter().all(|x| shared::usa::faune::volante(x.0)));
            }
            vues.extend(l.iter().map(|n| n.0).chain(nage.iter().map(|n| n.0)).chain(poissons.iter().map(|n| n.0)).chain((v.volantes)(p, true).into_iter().map(|x| x.0)));
            // Elles font des petits la ou elles naissent.
            for e in l.iter().chain(&nage).map(|n| n.0).filter(|e| sauvage(*e)) {
                if let Err(pourquoi) = shared::usa::faune::s_y_plait(e, p) {
                    tristes.push(format!("{} en {} ({} {}) : {pourquoi}", mk::label(e), c.mot, p.temperature(), p.downfall()));
                }
            }
        }
        assert!(tristes.is_empty(), "elles s'ennuient la ou elles naissent :\n{}", tristes.join("\n"));
        // Chaque bete sauvage nait quelque part ; l'okami, le kitsune et le castor aussi.
        for e in (FAUNE..FAUNE + SAUVAGES.len() as u32).chain([mk::OKAMI, mk::KITSUNE, shared::usa::betes::CASTOR, SAINT_BERNARD, BOUVIER]) {
            assert!(vues.contains(&e), "{} ne nait nulle part", mk::label(e));
        }
        assert!((v.betes)(GRAND_LAC).is_empty() && (v.volantes)(CIMES, false).is_empty());
        assert!(sauvages_de(EBOULIS).iter().any(|n| n.0 == BOUQUETIN) && sauvages_de(PESSIERE).iter().any(|n| n.0 == OURS_BRUN && n.1 == 1));
    }

    /// B8 : la marmotte siffle et detale quand l'aigle arrive ; un joueur debout la fait se dresser.
    #[test]
    fn la_marmotte_siffle() {
        let (mut srv, c) = pre([0, 0]);
        let rx = joueur(&mut srv, 1, c + Vec3::X * 40.0, None);
        let m = nait(&mut srv, MARMOTTE, c);
        srv.tick_mobs();
        assert_ne!(mob(&mut srv, m).am.faune.geste, geste::DRESSE, "rien ne vient");
        let aigle = nait(&mut srv, AIGLE_ROYAL, c + Vec3::new(6.0, 8.0, 0.0));
        srv.tick_mobs();
        let sifflets = rx.try_iter().filter(|x| matches!(x, shared::proto::ServerMsg::Sound { kind: shared::proto::sound::BETE, pitch: shared::proto::sound::BETE_SIFFLE, .. })).count();
        let mm = mob(&mut srv, m);
        assert!(sifflets >= 1 && mm.am.faune.geste == geste::DRESSE && mm.panic > 0.0, "elle siffle et detale");
        // Elle s'eloigne de l'aigle.
        let la = c + Vec3::new(6.0, 8.0, 0.0);
        for _ in 0..30 {
            mob(&mut srv, aigle).pos = la;
            srv.tick_mobs();
        }
        assert!(plat(mob(&mut srv, m).pos - la).length() > 7.5, "elle a detale : {:?}", mob(&mut srv, m).pos);
        // Un joueur debout a dix blocs : elle se dresse.
        let (mut srv2, c2) = pre([0, 0]);
        let _rx2 = joueur(&mut srv2, 1, c2 + Vec3::X * 9.0, None);
        let m2 = nait(&mut srv2, MARMOTTE, c2);
        srv2.tick_mobs();
        assert_eq!(mob(&mut srv2, m2).am.faune.geste, geste::DRESSE);
    }

    /// B9 : le cassenoix oublie une cache sur quatre, et c'est un arole qui pousse.
    #[test]
    fn le_cassenoix_plante_des_aroles() {
        let (mut srv, c) = pre([0, 0]);
        let at = cell(c);
        assert!(!srv.cache_du_cassenoix(at, false), "une cache retrouvee ne pousse pas");
        assert!(srv.cache_du_cassenoix(at, true));
        assert_eq!(srv.world.get(at).map(|x| x.0), Some(shared::woods::sapling(shared::woods::AROLE)));
        assert!(!srv.cache_du_cassenoix([at[0], at[1] + 3, at[2]], true), "pas en l'air");
        // Le cassenoix lui-meme, dans un bois froid, finit par cacher.
        let _rx = joueur(&mut srv, 1, c + Vec3::Z * 30.0, None);
        let n = nait(&mut srv, CASSENOIX, c + Vec3::X * 3.0);
        mob(&mut srv, n).am.faune.repos = 0;
        for _ in 0..20 {
            srv.tick_mobs();
        }
        assert!(mob(&mut srv, n).am.faune.repos > 1000, "il a cache une graine");
    }

    /// B9 : la vipere previent, puis mord qui reste.
    #[test]
    fn la_vipere_previent_puis_mord() {
        let (mut srv, c) = pre([0, 0]);
        srv.rules.difficulty = shared::rules::NORMAL;
        let _rx = joueur(&mut srv, 1, c + Vec3::X * 1.2, None);
        let v = nait(&mut srv, VIPERE, c);
        srv.tick_mobs();
        assert_eq!(mob(&mut srv, v).am.faune.geste, geste::QUEUE);
        let vie = srv.clients[&1].hp;
        for _ in 0..40 {
            srv.clients.get_mut(&1).unwrap().pos = (c + Vec3::X * 1.2).to_array();
            srv.tick_mobs();
        }
        assert!(srv.clients[&1].hp < vie, "elle a mordu");
    }

    /// B6 : un joueur enseveli est retrouve par le saint-bernard, degage et rechauffe ; un saint-bernard sauvage ne fait
    /// rien.
    #[test]
    fn le_saint_bernard_retrouve_l_enseveli() {
        let (mut srv, c) = pre([0, 0]);
        let rx = joueur(&mut srv, 1, c, None);
        assert!(!srv.enseveli(1));
        for y in 301..=303 {
            srv.world.set([0, y, 0], SNOW_BLOCK, 0);
        }
        assert!(srv.enseveli(1));
        srv.clients.get_mut(&1).unwrap().frozen = 120;
        let sauvage = nait(&mut srv, SAINT_BERNARD, c + Vec3::new(-8.0, 0.0, 0.0));
        let chien = nait(&mut srv, SAINT_BERNARD, c + Vec3::new(12.0, 0.0, 3.0));
        {
            let m = mob(&mut srv, chien);
            m.pet.owner = Some("maitre".into());
            m.pet.sitting = false;
        }
        let mut t = 0;
        while srv.enseveli(1) {
            srv.tick_mobs();
            t += 1;
            assert!(t < 600, "il n'est pas venu : il est a {:?}", mob(&mut srv, chien).pos);
        }
        assert!(mob(&mut srv, chien).pos.distance(c) < 4.0 && mob(&mut srv, sauvage).pos.distance(c) > 3.0);
        assert_eq!(srv.clients[&1].frozen, 0);
        assert!(srv.clients[&1].effects.has(shared::effects::REGENERATION));
        assert!(infos(&rx).iter().any(|t| t == TROUVE));
    }

    /// B6 : le bouvier ramene a son maitre une vache egaree.
    #[test]
    fn le_bouvier_ramene_la_vache() {
        let (mut srv, c) = pre([0, 0]);
        let _rx = joueur(&mut srv, 1, c, None);
        let cle = compagnons::owner_key(&srv.clients[&1].account);
        let v = nait(&mut srv, VACHE_BRUNE, c + Vec3::new(24.0, 0.0, 2.0));
        let b = nait(&mut srv, BOUVIER, c + Vec3::new(3.0, 0.0, 0.0));
        {
            let m = mob(&mut srv, b);
            m.pet.owner = Some(cle);
            m.pet.sitting = false;
        }
        let mut t = 0;
        while plat(mob(&mut srv, v).pos - c).length() > 13.0 {
            srv.clients.get_mut(&1).unwrap().pos = c.to_array();
            srv.tick_mobs();
            t += 1;
            let (pv, pb) = (mob(&mut srv, v).pos, mob(&mut srv, b).pos);
            assert!(t < 1600, "la vache est a {pv:?}, le chien a {pb:?}");
        }
    }

    /// B7 : une montagne vide se repeuple quand on y relache trois bouquetins eleves, pour tous et avec le monde ; la
    /// harde nait au sommet quand on y monte.
    #[test]
    fn une_montagne_vide_se_repeuple() {
        let (mut srv, _) = pre([0, 0]);
        let h = harde(srv.world.graine());
        let loin = [h[0] + 4 * MASSIF, h[2]];
        let (mut srv2, c) = pre(loin);
        std::mem::swap(&mut srv, &mut srv2);
        let v = crate::pays::vivant(SUISSE).unwrap();
        assert!((v.partie)(&srv, BOUQUETIN, c) && !(v.partie)(&srv, CHAMOIS, c), "pas de bouquetin hors de la harde");
        let _rx = joueur(&mut srv, 1, c + Vec3::X * 20.0, None);
        let mut eleves = Vec::new();
        for k in 0..LACHER {
            let id = nait(&mut srv, BOUQUETIN, c + Vec3::new(k as f64 * 2.0, 0.0, 0.0));
            mob(&mut srv, id).pet.kept = true;
            eleves.push(id);
        }
        // Deux ne suffisent pas, et un sauvage ne compte pas.
        mob(&mut srv, eleves[2]).pet.kept = false;
        srv.tick = 200;
        (v.suivi)(&mut srv);
        assert!((v.partie)(&srv, BOUQUETIN, c));
        mob(&mut srv, eleves[2]).pet.kept = true;
        srv.tick = 400;
        (v.suivi)(&mut srv);
        assert!(!(v.partie)(&srv, BOUQUETIN, c), "la montagne se repeuple");
        let (mx, mz) = massif(c.x.floor() as i32, c.z.floor() as i32);
        let coin = |dx: i32| Vec3::new(((mx + dx) * MASSIF + 5) as f64, 0.0, (mz * MASSIF + MASSIF - 5) as f64);
        assert!(!(v.partie)(&srv, BOUQUETIN, coin(0)) && (v.partie)(&srv, BOUQUETIN, coin(2)), "tout le massif, et lui seul");
        // Le monde le garde.
        let gardes = srv.world.extra.clone();
        let (mut autre, _) = pre([0, 0]);
        autre.world.extra = gardes;
        assert!(!autre.sans_bouquetins(c));
        // La harde, au sommet : elle nait quand un joueur monte, une fois.
        let (mut srv, _) = pre([0, 0]);
        for (a, b) in (-1..=1).flat_map(|a| (-1..=1).map(move |b| (a, b))) {
            srv.world.ensure(((h[0] >> 4) + a, (h[2] >> 4) + b));
        }
        let _rx = joueur(&mut srv, 1, Vec3::new(h[0] as f64, h[1] as f64, h[2] as f64 + 20.0), None);
        srv.tick = 200;
        (v.suivi)(&mut srv);
        let harde: Vec<f64> = srv.mobs.iter().filter(|m| m.skin == BOUQUETIN).map(|m| m.age).collect();
        assert_eq!(harde.len(), HARDE.0 + HARDE.1);
        assert_eq!(harde.iter().filter(|a| **a < 0.0).count(), HARDE.1, "trois cabris a prendre");
        srv.tick = 400;
        (v.suivi)(&mut srv);
        assert_eq!(srv.mobs.iter().filter(|m| m.skin == BOUQUETIN).count(), HARDE.0 + HARDE.1, "une seule harde");
    }

    /// B7 : dans le parc, on ne chasse ni ne coupe ; dehors, si.
    #[test]
    fn rien_ne_se_chasse_dans_le_parc() {
        let (srv0, _) = pre([0, 0]);
        let [x, z, r] = parc(srv0.world.graine());
        drop(srv0);
        for (o, dedans) in [([x, z], true), ([x + r + 40, z], false)] {
            let (mut srv, c) = pre(o);
            let rx = joueur(&mut srv, 1, c, None);
            assert_eq!(srv.protege(c), dedans);
            let e = nait(&mut srv, CHEVREUIL, c + Vec3::new(1.2, 0.0, 0.0));
            srv.clients.get_mut(&1).unwrap().last_hit = std::time::Instant::now() - std::time::Duration::from_secs(2);
            srv.attack_with(1, e, false);
            assert_eq!(mob(&mut srv, e).hp < mk::max_hp(CHEVREUIL), !dedans, "le chevreuil {}", if dedans { "dans le parc" } else { "dehors" });
            assert_eq!(infos(&rx).iter().any(|t| t == PARC), dedans);
            // Un arbre du parc ne se coupe pas.
            let bois = [o[0] + 2, 301, o[1] + 2];
            srv.world.set(bois, shared::woods::log(shared::woods::AROLE), 0);
            assert_eq!(srv.coupe_interdite(bois), dedans);
            assert!(!srv.coupe_interdite([o[0] + 3, 301, o[1] + 3]), "l'air se creuse toujours");
        }
    }
}
