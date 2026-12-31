//! Les betes et les creatures des USA (lots V8, V9 et V15) : ce que leur genre du Japon ne fait pas deja (voir
//! `shared::usa::betes`).
//!
//! - Le bison vit en troupeaux qui migrent : vers le sud quatre jours, vers le nord les quatre suivants, le jour, un
//!   tiers du temps ; le reste, il broute sans quitter les siens. Il charge qui l'approche a moins de 4,5 blocs les
//!   mains vides, et qui le frappe. Vingt-quatre tues par des joueurs dans une region de 512 blocs, et plus aucun
//!   troupeau n'y nait ; quatre bisons d'elevage relaches la l'y ramenent. En dessous, la region en oublie un par jour.
//! - L'epouvantail ne bouge pas le jour, sauf dix secondes apres un coup ; il fuit le feu, les torches, et qui en tient
//!   une ; le feu le brule deux fois plus vite.
//! - Le hors-la-loi fantome va par trois, tire a l'arbalete et recule quand on l'approche ; le jour l'efface.
//! - Le feu des marais s'eloigne de qui le suit ; qui le touche perd la vue trois secondes. Il s'eteint le jour.
//! - Le mineur fantome frappe trois coups dans la roche : la voute s'eboule sur le joueur, ou un filon parait et il s'en
//!   va. Une fois toutes les cinq minutes par joueur.
use super::*;
use shared::apport::{CUIVRE_NATIF, MINERAI_TURQUOISE};
use shared::gen::Pays;
use shared::usa::betes::*;
use shared::usa::contrees::*;

/// (espece, poids, plus petit groupe, plus grand).
pub(crate) type Naissance = (shared::mobs::Espece, u32, u32, u32);

/// La cle de `World::extra` des bisons tues par region.
const CHASSE: u8 = 201;
/// Le cote d'une region de chasse.
const REGION: i32 = 512;
/// Au-dela, les troupeaux n'y naissent plus.
pub(crate) const TROP_CHASSE: u32 = 24;
/// Tant de bisons d'elevage relaches les ramenent.
pub(crate) const LACHER: usize = 4;
/// A cette distance, il charge.
const APPROCHE: f64 = 4.5;
/// Le temps d'une charge, et le repos qui suit.
const CHARGE: i32 = 60;
const REPOS: i32 = 100;
/// Les cases ou l'on releve le milieu des troupeaux.
const CASE: f64 = 48.0;
/// Trois coups, un par seconde, puis la roche repond.
const COUP: i32 = 20;
/// Le meme joueur n'entend les coups qu'une fois toutes les cinq minutes.
const SILENCE: u64 = 6000;

/// Ce que fait une creature des USA.
#[derive(Clone, Copy, Default, Debug)]
pub(crate) struct Amerique {
    /// La charge d'un bison : sur qui, et pour combien de ticks.
    proie: Option<(u32, i32)>,
    repos: i32,
    /// Les PV vus au tour d'avant (l'epouvantail frappe se reveille).
    vie: f64,
    eveil: i32,
    /// Le feu qu'il fuit.
    feu: Option<Vec3>,
    /// Les coups du mineur : 0, rien encore ; -1, c'est fait.
    coups: i32,
    /// Depuis combien de ticks on suit ce feu des marais.
    suivi: i32,
    /// Les betes sauvages (voir `faune`).
    pub(crate) faune: super::faune::Faune,
    /// Une bete de la Terre que personne n'a gardee : elle s'en va loin de tous, et ne s'enregistre pas (voir
    /// `naissance_terre`).
    pub(crate) passage: bool,
}
crate::coutures::suit!(Amerique: feu, faune);

/// Les animaux d'une contree.
pub(crate) fn betes_de(p: Pays) -> Vec<Naissance> {
    let ferme = |plus: &[Naissance]| [&[(MOUTON, 8, 4, 4), (COCHON, 10, 4, 4), (POULE, 10, 4, 4), (VACHE, 8, 4, 4)], plus].concat();
    [du_troupeau(p, ferme), sauvages_de(p), legendes_de(p)].concat()
}

/// Les betes sauvages d'une contree (lots V10 a V13).
fn sauvages_de(p: Pays) -> Vec<Naissance> {
    // La foret de l'est : le cerf, le raton, l'opossum, la moufette, l'ours noir, le dindon.
    let bois = |plus: &[Naissance]| [&[(CERF_DE_VIRGINIE, 14, 2, 5), (RATON, 7, 1, 2), (OPOSSUM, 5, 1, 1), (MOUFETTE, 5, 1, 2), (DINDON_SAUVAGE, 8, 3, 6)], plus].concat();
    match p {
        HERBES_HAUTES | HERBES_COURTES | DUNES_HERBEUSES => vec![(ANTILOPE, 16, 4, 8), (CHIEN_DE_PRAIRIE, 14, 4, 7), (COYOTE, 6, 1, 2), (mk::UMA, 6, 3, 6), (CERF_DE_VIRGINIE, 4, 2, 3)],
        BADLANDS => vec![(ANTILOPE, 8, 3, 6), (CHIEN_DE_PRAIRIE, 10, 3, 6), (MOUFLON, 10, 3, 5), (COYOTE, 6, 1, 2), (CROTALE, 5, 1, 1), (mk::UMA, 5, 3, 6)],
        TEXAS => vec![(TATOU, 10, 1, 2), (ANTILOPE, 8, 3, 6), (CERF_DE_VIRGINIE, 8, 2, 4), (GEOCOUCOU, 5, 1, 1), (CROTALE, 5, 1, 1), (COYOTE, 5, 1, 2), (mk::UMA, 5, 3, 6)],
        SAVANE => bois(&[(TATOU, 4, 1, 1)]),
        CHENES => bois(&[]),
        CORNOUILLERS | FUMANTES | NOUVELLE_ANGLETERRE | PINEDE | BLANCHES => bois(&[(OURS_NOIR, 6, 1, 2)]),
        MAINE | BOIS_DU_NORD | MANOOMIN | GRAND_LAC => vec![(ORIGNAL, 10, 1, 2), (CERF_DE_VIRGINIE, 10, 2, 4), (OURS_NOIR, 7, 1, 2), (RATON, 5, 1, 2), (DINDON_SAUVAGE, 5, 3, 5)],
        BAYOU | EVERGLADES | MANGROVE | COTE_DU_GOLFE => vec![(CERF_DE_VIRGINIE, 8, 2, 3), (RATON, 10, 1, 3), (OPOSSUM, 8, 1, 1), (TATOU, 5, 1, 1), (PUMA, 2, 1, 1)],
        SAPINS_NOIRS | GEYSERS | TREMBLES | PINS_TORDUS => vec![(WAPITI, 12, 4, 8), (GRIZZLY, 5, 1, 2), (ORIGNAL, 5, 1, 2), (OURS_NOIR, 5, 1, 1), (PUMA, 3, 1, 1), (COYOTE, 4, 1, 2)],
        ALPINE | SOMMETS | GRANITE => vec![(MOUFLON, 14, 3, 6), (WAPITI, 8, 3, 6), (GRIZZLY, 4, 1, 2), (PUMA, 4, 1, 1)],
        CASCADES | FORET_PLUVIALE | COTE_DES_SEQUOIAS | SEQUOIAS => vec![(WAPITI, 10, 3, 6), (OURS_NOIR, 8, 1, 2), (CERF_DE_VIRGINIE, 8, 2, 4), (PUMA, 4, 1, 1), (RATON, 5, 1, 2)],
        GRAND_BASSIN | PLATEAU_ROUGE | MESA => vec![(MOUFLON, 10, 3, 5), (ANTILOPE, 6, 3, 5), (COYOTE, 8, 1, 2), (CROTALE, 7, 1, 1), (PUMA, 3, 1, 1), (GEOCOUCOU, 5, 1, 1), (mk::UMA, 7, 3, 6), (TORTUE_DU_DESERT, 4, 1, 1)],
        GRAND_CANYON => vec![(MOUFLON, 14, 3, 5), (CROTALE, 8, 1, 1), (COYOTE, 8, 1, 2), (PUMA, 3, 1, 1), (GEOCOUCOU, 5, 1, 1)],
        SONORA | GYPSE_BLANC | VALLEE_BRULANTE | DESERT_DE_SEL => vec![(CROTALE, 12, 1, 1), (TORTUE_DU_DESERT, 10, 1, 2), (GEOCOUCOU, 10, 1, 2), (COYOTE, 8, 1, 2), (TATOU, 6, 1, 2), (MOUFLON, 3, 2, 3)],
        COLLINES_DOREES | CHAPARRAL | VALLEE_CENTRALE => vec![(CERF_DE_VIRGINIE, 10, 2, 5), (COYOTE, 8, 1, 2), (PUMA, 3, 1, 1), (CROTALE, 4, 1, 1), (RATON, 5, 1, 2), (MOUFETTE, 5, 1, 2)],
        p if p.is_ocean() => vec![],
        _ => bois(&[]),
    }
}

/// Les betes des bucherons (lot V16), rares parmi les autres.
fn legendes_de(p: Pays) -> Vec<Naissance> {
    match p {
        HERBES_HAUTES | HERBES_COURTES | DUNES_HERBEUSES | BADLANDS => vec![(JACKALOPE, 3, 1, 2)],
        BLANCHES | FUMANTES => vec![(SQUONK, 2, 1, 1), (SPLINTERCAT, 1, 1, 1)],
        BOIS_DU_NORD | MANOOMIN | GRAND_LAC => vec![(HUGAG, 2, 1, 2), (SPLINTERCAT, 2, 1, 1)],
        SAPINS_NOIRS | CASCADES | MAINE => vec![(SPLINTERCAT, 2, 1, 1)],
        SONORA | MESA | PLATEAU_ROUGE | VALLEE_BRULANTE => vec![(CHAT_CACTUS, 3, 1, 2)],
        _ => vec![],
    }
}

/// Celles de l'eau : les nageuses, puis les poissons.
pub(crate) fn eaux_de(p: Pays) -> (Vec<Naissance>, Vec<Naissance>) {
    let froid = p.temperature() < 0.5;
    let (mut nage, poissons) = match p {
        MER_ATLANTIQUE => (vec![(HOMARD, 12, 1, 3), (CRABE_BLEU, 8, 1, 3), (BALEINE, 2, 1, 2), (mk::IRUKA, 4, 1, 2)], vec![(mk::SABA, 10, 3, 6), (SAUMON_DES_LACS, 5, 2, 4)]),
        GOLFE => (vec![(LAMANTIN, 6, 1, 2), (CRABE_BLEU, 12, 2, 4), (mk::IRUKA, 6, 1, 3)], vec![(mk::NETTAIGYO, 14, 5, 8), (mk::SABA, 6, 3, 5)]),
        PACIFIQUE | VARECH => (vec![(LOUTRE, 12, 2, 5), (OTARIE, 10, 2, 5), (BALEINE, 2, 1, 2), (CRABE_BLEU, 5, 1, 2)], vec![(mk::SABA, 10, 3, 6), (SAUMON_DES_LACS, 10, 2, 5)]),
        BAYOU | EVERGLADES | MANGROVE => (vec![(ALLIGATOR, 14, 1, 3), (TORTUE_HAPPEUSE, 8, 1, 1), (LAMANTIN, if p == BAYOU { 1 } else { 5 }, 1, 2)], vec![(SILURE, 12, 1, 3), (PERCHE_NOIRE, 10, 2, 4)]),
        COTE_DU_GOLFE => (vec![(ALLIGATOR, 8, 1, 2), (CRABE_BLEU, 10, 1, 3), (LAMANTIN, 4, 1, 1)], vec![(PERCHE_NOIRE, 10, 2, 4), (SILURE, 6, 1, 2)]),
        MARAIS_SALES => (vec![(CRABE_BLEU, 14, 2, 4), (TORTUE_HAPPEUSE, 4, 1, 1)], vec![(mk::SABA, 8, 2, 4), (PERCHE_NOIRE, 6, 2, 3)]),
        COTE_DES_SEQUOIAS | FORET_PLUVIALE | CASCADES => (vec![(OTARIE, 8, 2, 4), (CASTOR, 8, 2, 3)], vec![(SAUMON_DES_LACS, 14, 3, 6)]),
        _ if froid => (vec![(CASTOR, 12, 2, 4)], vec![(SAUMON_DES_LACS, 10, 2, 4), (PERCHE_NOIRE, 8, 2, 3)]),
        _ => (vec![(CASTOR, 8, 2, 3), (TORTUE_HAPPEUSE, 8, 1, 1)], vec![(SILURE, 12, 1, 3), (PERCHE_NOIRE, 12, 2, 4)]),
    };
    // Le castor ne vit pas dans un torrent du desert.
    nage.retain(|n| !shared::usa::faune::sauvage(n.0) || shared::usa::faune::s_y_plait(n.0, p).is_ok());
    (nage, poissons)
}

/// Celles de l'air, le jour ou la nuit : l'espece, la part des essais ou elle vient, son groupe, sa hauteur.
pub(crate) fn volantes_de(p: Pays, jour: bool) -> Vec<(shared::mobs::Espece, f64, i32, f64)> {
    let (t, h) = (p.temperature(), p.downfall());
    let mut v = Vec::new();
    if p.is_ocean() {
        if jour && p != GOLFE {
            v.push((PYGARGUE, 0.02, 1, 18.0));
        }
        return v;
    }
    if !jour {
        if t > 0.4 && h > 0.35 {
            v.push((LUCIOLE, if matches!(p, FUMANTES | CORNOUILLERS | BAYOU | SAVANE) { 0.9 } else { 0.5 }, 8, 1.5));
        }
        return v;
    }
    if matches!(p, HERBES_HAUTES | CHENES | SAVANE | TEXAS | COLLINES_DOREES | VALLEE_CENTRALE | CORNOUILLERS) {
        v.push((MONARQUE, 0.25, 8, 2.0));
    }
    if t > 0.3 && !matches!(p, DESERT_DE_SEL | GYPSE_BLANC) {
        v.push((COLIBRI, 0.12, 2, 2.0));
    }
    if matches!(p, GRAND_CANYON | PLATEAU_ROUGE | MESA | SONORA | CHAPARRAL | COLLINES_DOREES) {
        v.push((CONDOR, 0.03, 1, 26.0));
    } else if h > 0.4 {
        v.push((PYGARGUE, 0.03, 1, 18.0));
    }
    v
}

/// Les betes de ferme et le bison d'une contree.
fn du_troupeau(p: Pays, ferme: impl Fn(&[Naissance]) -> Vec<Naissance>) -> Vec<Naissance> {
    match p {
        HERBES_HAUTES | HERBES_COURTES | DUNES_HERBEUSES | BADLANDS => vec![(BISON, 24, 8, 16), (VACHE, 5, 4, 4), (POULE, 4, 4, 4), (DINDON, 4, 3, 5)],
        TEXAS => vec![(VACHE, 20, 4, 8), (BISON, 8, 8, 12), (COCHON, 4, 4, 4), (POULE, 4, 4, 4), (DINDON, 6, 3, 5)],
        SAPINS_NOIRS | GEYSERS | SAVANE => ferme(&[(BISON, 10, 6, 10), (DINDON, 6, 3, 5)]),
        MAINE | NOUVELLE_ANGLETERRE | PINEDE | BLANCHES | FUMANTES | CORNOUILLERS | BOIS_DU_NORD | CHENES => ferme(&[(DINDON, 14, 3, 6)]),
        TREMBLES | PINS_TORDUS | ALPINE | GRANITE | CASCADES | GRAND_BASSIN | PLATEAU_ROUGE | MESA => vec![(MOUTON, 12, 4, 4), (VACHE, 6, 3, 4)],
        SOMMETS | DESERT_DE_SEL | GYPSE_BLANC | VALLEE_BRULANTE | GRAND_CANYON | SONORA => vec![],
        p if p.is_ocean() => vec![],
        _ => ferme(&[(DINDON, 4, 3, 5)]),
    }
}

/// Les monstres d'une contree, au sol.
pub(crate) fn monstres_de(p: Pays) -> Vec<Naissance> {
    if p.is_ocean() {
        return vec![];
    }
    let mut v = vec![(EPOUVANTAIL, 100, 2, 4)];
    v.push(match p {
        HERBES_COURTES | DUNES_HERBEUSES | BADLANDS | TEXAS | GRAND_BASSIN | DESERT_DE_SEL | PLATEAU_ROUGE | GRAND_CANYON | SONORA | GYPSE_BLANC | VALLEE_BRULANTE | MESA | CHAPARRAL => (HORS_LA_LOI, 70, 3, 3),
        _ => (HORS_LA_LOI, 25, 3, 3),
    });
    if matches!(p, BAYOU | EVERGLADES | MANGROVE | MARAIS_SALES | MANOOMIN) {
        v.push((FEU_DES_MARAIS, 70, 2, 3));
    }
    if matches!(p, BOIS_DU_NORD | MANOOMIN | MAINE | BLANCHES | SAPINS_NOIRS) {
        v.push((HIDEBEHIND, 14, 1, 1));
    }
    if matches!(p, FUMANTES | CORNOUILLERS) {
        v.push((WAMPUS, 18, 1, 1));
    }
    v
}

/// Ceux du sous-sol.
pub(crate) fn monstres_du_fond() -> Vec<Naissance> {
    vec![(MINEUR_FANTOME, 100, 1, 2), (HORS_LA_LOI, 30, 3, 3)]
}

/// Le milieu des troupeaux, releve une fois par tick : par case de 48 blocs.
pub(crate) type Troupeaux = rustc_hash::FxHashMap<(i32, i32), Vec3>;

fn case(p: Vec3) -> (i32, i32) {
    ((p.x / CASE).floor() as i32, (p.z / CASE).floor() as i32)
}

pub(crate) fn troupeaux(mobs: &[Mob]) -> Troupeaux {
    let mut t: rustc_hash::FxHashMap<(i32, i32), (Vec3, f64)> = Default::default();
    for m in mobs.iter().filter(|m| m.skin == BISON && m.hp > 0.0) {
        let e = t.entry(case(m.pos)).or_insert((Vec3::ZERO, 0.0));
        *e = (e.0 + m.pos, e.1 + 1.0);
    }
    t.into_iter().map(|(k, (s, n))| (k, s / n)).collect()
}

/// Ou va un troupeau ce jour-la : au sud (+z) quatre jours, au nord les quatre suivants, un peu de biais.
pub(crate) fn cap(jour: u64, p: Vec3) -> Vec3 {
    let saison = jour / 4;
    let biais = shared::util::hash((p.x / 256.0).floor() as i32, saison as i32, (p.z / 256.0).floor() as i32, 0xB150) % 1000;
    let a = (biais as f64 / 1000.0 - 0.5) * 0.9;
    Vec3::new(a.sin(), 0.0, if saison.is_multiple_of(2) { a.cos() } else { -a.cos() })
}

fn region(p: Vec3) -> (i32, i32) {
    ((p.x.floor() as i32).div_euclid(REGION), (p.z.floor() as i32).div_euclid(REGION))
}

impl Server {
    fn chasse(&self, r: (i32, i32)) -> u32 {
        self.world.extra.iter().filter(|x| x.0 == CHASSE).map(|x| crate::world::unpack_inhabited(x.1)).find(|x| x.0 == r).map_or(0, |x| x.1)
    }

    fn note_chasse(&mut self, r: (i32, i32), n: u32) {
        self.world.extra.retain(|x| x.0 != CHASSE || crate::world::unpack_inhabited(x.1).0 != r);
        if n > 0 {
            self.world.extra.push((CHASSE, crate::world::pack_inhabited(r, n)));
        }
    }

    /// Les troupeaux ont-ils quitte cette region ?
    pub(crate) fn sans_bisons(&self, p: Vec3) -> bool {
        self.chasse(region(p)) >= TROP_CHASSE
    }

    /// Un joueur a tue un bison la.
    pub(crate) fn bison_tue(&mut self, who: u32, at: Vec3) {
        let r = region(at);
        let n = self.chasse(r);
        if n >= TROP_CHASSE {
            return;
        }
        self.note_chasse(r, n + 1);
        if n + 1 == TROP_CHASSE * 2 / 3 {
            self.info(who, "Les bisons se font rares dans cette région");
        } else if n + 1 == TROP_CHASSE {
            self.info(who, "Plus aucun troupeau de bisons ne reviendra ici, sauf si l'on y relâche des bisons élevés");
        }
    }

    /// Chaque jour, une region oublie un bison tue ; toutes les dix secondes, les bisons d'elevage relaches ramenent
    /// les troupeaux.
    pub(crate) fn suivi_des_bisons(&mut self) {
        if !self.tick.is_multiple_of(200) {
            return;
        }
        let regions: Vec<((i32, i32), u32)> = self.world.extra.iter().filter(|x| x.0 == CHASSE).map(|x| crate::world::unpack_inhabited(x.1)).collect();
        for (r, n) in regions {
            if n < TROP_CHASSE {
                if self.tick.is_multiple_of(24_000) {
                    self.note_chasse(r, n - 1);
                }
                continue;
            }
            let laches = self.mobs.iter().filter(|m| m.skin == BISON && m.pet.kept && m.age >= 0.0 && m.hp > 0.0 && m.leash.head.is_none() && region(m.pos) == r).count();
            if laches >= LACHER {
                self.note_chasse(r, 0);
                let la: Vec<u32> = self.clients.iter().filter(|(_, c)| c.ready && c.dim == self.dim && region(Vec3::from(c.pos)) == r).map(|(id, _)| *id).collect();
                for id in la {
                    self.info(id, "Les bisons sont de retour dans cette région");
                }
            }
        }
    }

    /// Une pierre du sol, que personne n'a taillee.
    fn roche(&self, p: [i32; 3]) -> bool {
        self.world.get(p).is_some_and(|(b, _)| matches!(b, STONE | SLATE | GRAVEL) || shared::usa::mines::roche_mere(b))
    }

    /// La voute s'eboule sur `p` : jusqu'a trois pierres par colonne, au-dessus de neuf colonnes, tombent en gravier.
    pub(crate) fn eboulement(&mut self, p: Vec3) -> usize {
        let o = cell(p);
        let mut n = 0;
        for (dx, dz) in (-1..=1).flat_map(|a| (-1..=1).map(move |b| (a, b))) {
            let Some(bas) = (2..8).map(|y| [o[0] + dx, o[1] + y, o[2] + dz]).find(|q| self.world.get(*q).is_some_and(|(b, _)| b != AIR)) else { continue };
            for k in 0..3 {
                let q = [bas[0], bas[1] + k, bas[2]];
                if !self.roche(q) {
                    break;
                }
                self.start_fall_hurting(q, GRAVEL, 0, 1.0);
                n += 1;
            }
        }
        n
    }

    /// Un filon parait dans la paroi, pres de `p` : deux a quatre blocs de minerai. Ou, s'il a trouve la place.
    pub(crate) fn filon(&mut self, p: Vec3) -> Option<[i32; 3]> {
        let o = cell(p);
        let cote = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];
        let plus = |q: [i32; 3], d: [i32; 3]| [q[0] + d[0], q[1] + d[1], q[2] + d[2]];
        let mut parois = Vec::new();
        for y in 0..4 {
            for (dx, dz) in (-4..=4).flat_map(|a| (-4..=4).map(move |b| (a, b))) {
                let q = [o[0] + dx, o[1] + y, o[2] + dz];
                if self.roche(q) && cote.iter().any(|d| self.world.get(plus(q, *d)).is_some_and(|x| x.0 == AIR)) {
                    parois.push(q);
                }
            }
        }
        if parois.is_empty() {
            return None;
        }
        let la = parois[self.rng.range(0, parois.len() as i32) as usize];
        let minerai = [GOLD_ORE, GOLD_ORE, CUIVRE_NATIF, CUIVRE_NATIF, MINERAI_TURQUOISE, IRON_ORE, COAL_ORE][self.rng.range(0, 7) as usize];
        self.world.set(la, minerai, 0);
        for _ in 0..3 {
            let q = plus(la, cote[self.rng.range(0, 6) as usize]);
            if self.roche(q) {
                self.world.set(q, minerai, 0);
            }
        }
        Some(la)
    }
}

impl crate::tour::Tour<'_> {
    /// Le bison : sa charge, la marche du troupeau. Rien : il broute, s'accouple ou suit comme un autre animal.
    pub(super) fn bison_step(&mut self, m: &mut Mob, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], herds: &Troupeaux, speed: f64, day: bool, acts: &mut Vec<Act>) -> Option<(Vec3, Option<Vec3>)> {
        m.am.repos -= 1;
        if m.age < 0.0 || m.seat.is_some() || m.leash.head.is_some() {
            return None;
        }
        let near = players.iter().filter(|p| !p.3).map(|p| (p, p.1.distance(m.pos))).min_by(|a, b| a.1.total_cmp(&b.1));
        if m.am.proie.is_none() && m.am.repos <= 0 {
            if let Some((p, d)) = near {
                // Frappe, il fait face ; approche les mains vides aussi, s'il est sauvage.
                let frappe = m.panic > 0.0 && d < 16.0;
                let trop_pres = !m.pet.kept && m.love <= 0.0 && d < APPROCHE && !p.2.is_some_and(|h| mk::tempts(BISON, h));
                if frappe || trop_pres {
                    m.am.proie = Some((p.0, CHARGE));
                    acts.push(Act::Send(ServerMsg::Sound { pos: cell(m.pos), kind: shared::proto::sound::USHI_ONI, pitch: 0 }));
                }
            }
        }
        if let Some((id, t)) = m.am.proie {
            m.panic = 0.0;
            let Some(p) = players.iter().find(|p| p.0 == id && !p.3 && t > 0) else {
                (m.am.proie, m.am.repos) = (None, REPOS);
                return None;
            };
            m.am.proie = Some((id, t - 1));
            let flat = Vec3::new(p.1.x - m.pos.x, 0.0, p.1.z - m.pos.z);
            let dir = flat.normalize_or_zero();
            let (hw, _) = m.dims();
            if flat.length() < hw + 0.9 && (p.1.y - m.pos.y).abs() < 1.8 {
                acts.push(Act::Hurt(id, m.melee(), dir * 12.0 + Vec3::Y * 6.0, m.id));
                (m.am.proie, m.am.repos) = (None, REPOS);
            }
            return Some((dir * speed * mk::pace(1.9), Some(dir)));
        }
        if m.love > 0.0 || m.panic > 0.0 || near.is_some_and(|(p, d)| d < m.tempt_range() && p.2.is_some_and(|h| mk::tempts(BISON, h))) {
            return None;
        }
        // Le troupeau : il le rejoint s'il s'en ecarte, et marche avec lui.
        let milieu = *herds.get(&case(m.pos))?;
        let ecart = Vec3::new(milieu.x - m.pos.x, 0.0, milieu.z - m.pos.z);
        let quart = shared::util::hash((milieu.x / 256.0).floor() as i32, 7, (milieu.z / 256.0).floor() as i32, 0xB150) as u64 % 3;
        let marche = day && !m.pet.kept && (self.srv.tick / 1200 + quart).is_multiple_of(3);
        let dir = if marche { (cap(self.srv.day, milieu) + ecart * 0.02).normalize_or_zero() } else if ecart.length() > 12.0 { ecart.normalize_or_zero() } else { return None };
        // Ni dans l'eau, ni dans le vide.
        let devant = cell(m.pos + dir * 3.0);
        let sol = (-3..=1).find_map(|dy| self.srv.world.get([devant[0], devant[1] + dy, devant[2]]).filter(|(b, _)| *b != AIR));
        if sol.is_none_or(|(b, _)| matches!(b, WATER | LAVA)) {
            return None;
        }
        Some((dir * speed * if marche { 1.0 } else { mk::pace(0.8) }, Some(dir)))
    }

    /// L'epouvantail : s'il reste fige (le jour, si on le laisse tranquille), et le feu qu'il fuit.
    pub(super) fn epouvantail_step(&mut self, m: &mut Mob, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], day: bool) -> (bool, Option<Vec3>) {
        if m.hp < m.am.vie {
            m.am.eveil = 200;
        }
        m.am.eveil -= 1;
        // La paille brule deux fois plus vite.
        if m.fire > 0 && m.fire % 20 == 0 {
            m.hp -= 1.0;
        }
        m.am.vie = m.hp;
        if day && m.am.eveil <= 0 {
            m.target = None;
            return (true, None);
        }
        if (self.srv.tick + m.id as u64).is_multiple_of(10) {
            let flamme = |h: shared::items::Id| matches!(h as B, TORCH | FIRE | LANTERN) || matches!(h, items::LAVA_BUCKET | items::LIGHTER);
            let torche = players.iter().filter(|p| p.1.distance(m.pos) < 7.0 && p.2.is_some_and(flamme)).map(|p| p.1).next();
            let o = cell(m.pos);
            m.am.feu = torche.or_else(|| {
                (-4..=4)
                    .flat_map(|x| (-4..=4).flat_map(move |z| (-1..=2).map(move |y| [o[0] + x, o[1] + y, o[2] + z])))
                    .find(|q| self.srv.world.get(*q).is_some_and(|(b, _)| matches!(b, TORCH | FIRE | IRORI | LAVA)))
                    .map(|q| Vec3::new(q[0] as f64 + 0.5, q[1] as f64, q[2] as f64 + 0.5))
            });
        }
        (false, m.am.feu)
    }

    /// Un fantome au grand jour s'efface.
    pub(super) fn s_efface(&mut self, m: &Mob, day: bool) -> bool {
        if !day || m.pet.kept || m.skin != HORS_LA_LOI {
            return false;
        }
        let c = cell(m.pos);
        self.srv.top_solid(c[0], c[2]).is_none_or(|top| top < c[1] + 1) && self.rng.range(0, 60) == 0
    }

    /// Le mineur : trois coups dans la roche, puis l'eboulement ou le filon. Vrai : il frappe et ne bouge pas.
    pub(super) fn mineur_step(&mut self, m: &mut Mob, target: Option<(u32, Vec3, f64)>) -> bool {
        if m.am.coups < 0 {
            return false;
        }
        if m.am.coups == 0 {
            let Some((id, _, d)) = target else { return false };
            let c = cell(m.pos);
            let fond = self.srv.top_solid(c[0], c[2]).is_some_and(|top| top > c[1] + 5);
            if d > 12.0 || !fond || self.srv.mineur_next.get(&id).is_some_and(|t| *t > self.srv.tick) {
                return false;
            }
            let t = self.srv.tick + SILENCE;
            self.plus(move |s| {
                s.mineur_next.insert(id, t);
            });
        }
        if m.am.coups % COUP == 0 && m.am.coups < 3 * COUP {
            self.sound(cell(m.pos), shared::proto::sound::SMITH, 0);
        }
        m.am.coups += 1;
        if m.am.coups < 3 * COUP + 10 {
            return true;
        }
        m.am.coups = -1;
        if !self.srv.game.on(shared::gamerules::MOB_GRIEFING) {
            return false;
        }
        let Some((id, p, _)) = target else { return false };
        if self.rng.chance(0.5) {
            self.plus(move |s| {
                if s.eboulement(p) > 0 {
                    s.info(id, "La voûte s'éboule !");
                }
            });
        } else {
            let at = m.pos;
            self.plus(move |s| {
                if s.filon(at).is_some() {
                    s.info(id, "Le mineur fantôme te montre un filon");
                }
            });
            m.dead = true;
        }
        false
    }

    /// Le feu des marais : il flotte, recule devant qui le suit, aveugle qui le touche, s'eteint au jour.
    pub(super) fn feu_des_marais_step(&mut self, m: &mut Mob, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], day: bool) {
        if !m.pet.kept && ((day && self.rng.range(0, 40) == 0) || m.am.suivi > 1200) {
            m.dead = true;
            return;
        }
        let near = players.iter().filter(|p| !p.3).map(|p| (p, p.1.distance(m.pos))).min_by(|a, b| a.1.total_cmp(&b.1));
        let a = m.id as f64 * 2.399 + (self.srv.tick / 100) as f64 * 0.7;
        let derive = Vec3::new(a.sin(), 0.0, a.cos());
        let want = match near {
            Some((p, d)) if d < 1.6 => {
                let id = p.0;
                self.plus(move |s| s.give_effect(id, shared::effects::Effect::new(shared::effects::BLINDNESS, 0, 60)));
                m.dead = true;
                return;
            }
            Some((p, d)) if d < 8.0 => {
                m.am.suivi += 1;
                let loin = Vec3::new(m.pos.x - p.1.x, 0.0, m.pos.z - p.1.z).normalize_or_zero();
                (loin + derive * 0.5).normalize_or_zero() * 5.0
            }
            Some((p, d)) if d < 24.0 && d > 11.0 => Vec3::new(p.1.x - m.pos.x, 0.0, p.1.z - m.pos.z).normalize_or_zero() * 1.6,
            _ => derive * 0.6,
        };
        // A un bloc et demi du sol ou de l'eau, en dansant ; un mur le fait monter.
        let c = cell(m.pos);
        let sol = (0..10).map(|k| c[1] - k).find(|y| self.srv.world.get([c[0], *y, c[2]]).is_some_and(|(b, bm)| blocks::solid(b, bm) || b == WATER)).map_or(m.pos.y - 3.0, |y| y as f64 + 1.0);
        let haut = sol + 1.2 + (self.srv.tick as f64 * 0.08 + m.id as f64).sin() * 0.3;
        let devant = cell(m.pos + want.normalize_or_zero() * 0.8);
        let mur = self.srv.world.get(devant).is_some_and(|(b, bm)| blocks::solid(b, bm));
        let vy = if mur { 4.0 } else { (haut - m.pos.y).clamp(-3.0, 3.0) * 1.5 };
        let want = if mur { Vec3::ZERO } else { want };
        m.vel += (Vec3::new(want.x, vy, want.z) - m.vel) * 0.15;
        m.pos += m.vel * DT;
        m.yaw = near.map_or(m.yaw, |(p, _)| (p.1.x - m.pos.x).atan2(p.1.z - m.pos.z));
        m.on_ground = false;
    }
}

/// Ce que laisse une creature des USA : la table de sa fiche, plus Butin ; cuit si elle brulait ; un petit, rien ; un
/// mouton, sa laine s'il l'a.
pub(crate) fn butin(m: &Mob, looting: i32, rng: &mut Rng) -> Option<Vec<Stack>> {
    let f = shared::betes::fiche(m.skin)?;
    // Une vraie bete donne la viande de son poids (voir `etable`) : une vache maigre moins qu'une grasse, un veau peu.
    if let Some(q) = m.ferme.as_deref() {
        let part = (q.bete.masse / q.bete.espece().adulte).min(1.5);
        let cuit = |id: shared::items::Id| if m.fire > 0 { shared::craft::smelt(id).filter(|r| items::meal(*r).is_some() && items::meal(id).is_some()).unwrap_or(id) } else { id };
        let mut v: Vec<Stack> = f
            .butin
            .iter()
            .map(|(id, _, hi)| Stack::new(cuit(*id), (*hi as f64 * part + rng.d() * 0.5).floor() as u8 + rng.range(0, looting + 1) as u8))
            .filter(|s| s.n > 0)
            .collect();
        if q.laine >= 1.0 {
            v.push(Stack::new(m.fleece() as shared::items::Id, q.laine as u8));
        }
        return Some(v);
    }
    if m.age < 0.0 {
        return Some(Vec::new());
    }
    let mut v: Vec<Stack> = f
        .butin
        .iter()
        .filter_map(|(id, lo, hi)| {
            let n = rng.range(*lo as i32, *hi as i32 + 1) + rng.range(0, looting + 1);
            let id = if m.fire > 0 { shared::craft::smelt(*id).filter(|r| items::meal(*r).is_some() && items::meal(*id).is_some()).unwrap_or(*id) } else { *id };
            (n > 0).then(|| Stack::new(id, n as u8))
        })
        .collect();
    if (m.skin == MOUTON || shared::ferme::toison(m.skin).is_some()) && m.shorn <= 0.0 {
        v.push(Stack::new(m.fleece() as shared::items::Id, 1));
    }
    Some(v)
}

impl Mob {
    /// L'espece qu'elle est : la sienne si c'est une creature de pays, sinon son genre.
    pub(crate) fn espece(&self) -> shared::mobs::Espece {
        shared::betes::espece(self.kind, self.skin)
    }

    /// Une creature de pays : elle ne s'arme pas, ne brule pas au soleil, ne chasse pas les villageois.
    pub(crate) fn de_pays(&self) -> bool {
        shared::betes::fiche(self.skin).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::terre::{JAPON, USA};
    use std::sync::mpsc;

    type Boite = mpsc::Receiver<ServerMsg>;

    /// Une prairie de 81 blocs de cote en altitude, aux USA.
    fn prairie() -> (Server, Vec3) {
        let mut srv = Server::new(7, None);
        // (L'ancienne regle ; les vraies betes ont leurs essais dans `etable`.)
        srv.game.0[shared::gamerules::VRAI_VIVANT] = 0;
        srv.dim = USA;
        srv.world.dim = USA;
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

    fn joueur(srv: &mut Server, pos: Vec3, tient: Option<shared::items::Id>) -> Boite {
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

    fn avance(srv: &mut Server) {
        srv.tick += 1;
        srv.tick_mobs();
    }

    /// V8 : les cinq betes de ferme mangent, font des petits de leur espece, qui se gardent d'une partie a l'autre ; le
    /// lait, la laine, l'oeuf.
    #[test]
    fn les_cinq_betes_de_ferme() {
        for e in [VACHE, COCHON, MOUTON, POULE, DINDON] {
            let (mut srv, c) = prairie();
            let mange = shared::betes::fiche(e).unwrap().mange[0];
            let _rx = joueur(&mut srv, c, Some(mange));
            let (a, b) = (nait(&mut srv, e, c + Vec3::X * 2.0), nait(&mut srv, e, c - Vec3::X * 2.0));
            assert_eq!((mob(&mut srv, a).espece(), mob(&mut srv, a).max_hp()), (e, mk::max_hp(e)));
            srv.interact(1, a);
            srv.interact(1, b);
            assert!(mob(&mut srv, a).love > 0.0 && mob(&mut srv, b).love > 0.0, "{}", mk::label(e));
            for t in 0..20 * 20 {
                srv.tick_mobs();
                if t % 20 == 0 {
                    srv.breed_cycle();
                }
            }
            srv.mettre_bas();
            let petits: Vec<u32> = srv.mobs.iter().filter(|m| m.age < 0.0).map(|m| m.espece()).collect();
            assert_eq!(petits, vec![e], "un petit {}", mk::label(e));
            // Garde d'une partie a l'autre sous son numero.
            let saves = srv.mob_saves();
            assert!(saves.iter().filter(|s| s.kind == e).count() == 3);
            let (mut autre, _) = prairie();
            saves.into_iter().for_each(|s| autre.restore_mob(s));
            assert_eq!(autre.mobs.iter().filter(|m| m.espece() == e).count(), 3);
        }
        let (mut srv, c) = prairie();
        let _rx = joueur(&mut srv, c, Some(items::BUCKET));
        let vache = nait(&mut srv, VACHE, c + Vec3::X * 2.0);
        let bison = nait(&mut srv, BISON, c - Vec3::X * 2.0);
        assert!(!srv.milk_interact(1, bison) && srv.milk_interact(1, vache));
        let mouton = nait(&mut srv, MOUTON, c + Vec3::Z * 2.0);
        assert!(shared::dyes::wool_color(mob(&mut srv, mouton).shear_wool().unwrap()).is_some());
        let poule = nait(&mut srv, POULE, c - Vec3::Z * 2.0);
        mob(&mut srv, poule).egg = 0.0;
        srv.tick_mobs();
        assert!(srv.drops.iter().any(|d| matches!(d.stack.id, items::EGG | items::AO_TAMAGO | items::CHA_TAMAGO)));
    }

    /// V9 : il charge qui l'approche les mains vides, pas qui lui tend du ble, ni quand il est d'elevage.
    #[test]
    fn le_bison_charge() {
        for (tient, eleve, charge) in [(None, false, true), (Some(shared::apport::GERBE_BLE), false, false), (None, true, false)] {
            let (mut srv, c) = prairie();
            let rx = joueur(&mut srv, c, tient);
            let b = nait(&mut srv, BISON, c + Vec3::X * 3.5);
            mob(&mut srv, b).pet.kept = eleve;
            let avant = srv.clients[&1].hp;
            for _ in 0..60 {
                srv.tick_mobs();
            }
            assert_eq!(srv.clients[&1].hp < avant, charge, "tient {tient:?}, eleve {eleve}");
            drop(rx);
        }
    }

    /// Le message de mort et le carnet nomment la creature du pays, pas celle dont elle a le comportement, meme si elle
    /// est partie avant que son trait n'arrive ; un nobushi reste un nobushi, et un lanceur n'est personne.
    #[test]
    fn le_message_de_mort_nomme_le_vrai_tueur() {
        let morts = |rx: &std::sync::mpsc::Receiver<shared::proto::ServerMsg>| rx.try_iter().filter_map(|m| if let shared::proto::ServerMsg::Died { message, .. } = m { Some(message) } else { None }).collect::<Vec<_>>();
        let pret = |srv: &mut Server| {
            let cl = srv.clients.get_mut(&1).unwrap();
            (cl.hp, cl.inv_t) = (0.5, 0.0);
            cl.name.clone()
        };
        // D'un tir, de bout en bout : la creature vise, tire, et n'est plus la quand le trait touche.
        for (e, qui) in [(HORS_LA_LOI, "un hors-la-loi fantôme"), (mk::NOBUSHI, "un nobushi")] {
            let (mut srv, c) = prairie();
            let rx = joueur(&mut srv, c, None);
            let nom = pret(&mut srv);
            let t = nait(&mut srv, e, c + Vec3::X * 7.0);
            for _ in 0..400 {
                srv.tick_mobs();
                if !srv.projs.is_empty() {
                    srv.mobs.retain(|m| m.id != t);
                }
                srv.tick_projs();
                if srv.clients[&1].hp <= 0.0 {
                    srv.kill(1);
                    break;
                }
            }
            assert_eq!(morts(&rx), [format!("{qui} abat {nom} d'un tir")]);
            assert_eq!(srv.clients[&1].kiroku.mobs.get(&e), Some(&[0, 1]), "le carnet, {qui}");
        }
        // Au corps a corps, la nuit (le jour, l'epouvantail ne bouge pas).
        let (mut srv, c) = prairie();
        srv.time = 0.75;
        let rx = joueur(&mut srv, c, None);
        let nom = pret(&mut srv);
        nait(&mut srv, EPOUVANTAIL, c + Vec3::X * 1.5);
        for _ in 0..200 {
            srv.tick_mobs();
            if srv.clients[&1].hp <= 0.0 {
                srv.kill(1);
                break;
            }
        }
        assert_eq!(morts(&rx), [format!("un épouvantail terrasse {nom}")]);
        assert_eq!(srv.clients[&1].kiroku.mobs.get(&EPOUVANTAIL), Some(&[0, 1]));
        // Un lanceur : personne n'a tire.
        let (mut srv, c) = prairie();
        let rx = joueur(&mut srv, c, None);
        let nom = pret(&mut srv);
        srv.spawn_shot(c + Vec3::new(-2.0, 1.0, 0.0), Vec3::X * 30.0, 0, 2.0, None, None);
        for _ in 0..20 {
            srv.tick_projs();
        }
        srv.kill(1);
        assert_eq!(morts(&rx), [format!("Un tir abat {nom}")]);
    }

    /// V9 : un troupeau reste ensemble et marche vers le sud, puis, quatre jours plus tard, vers le nord.
    #[test]
    fn le_troupeau_migre() {
        assert!(cap(0, Vec3::ZERO).z > 0.8 && cap(4, Vec3::ZERO).z < -0.8 && cap(8, Vec3::ZERO).z > 0.8);
        let (mut srv, c) = prairie();
        let _rx = joueur(&mut srv, c + Vec3::new(30.0, 0.0, 0.0), None);
        for k in 0..12 {
            nait(&mut srv, BISON, c + Vec3::new((k % 4) as f64 * 2.5 - 10.0, 0.0, (k / 4) as f64 * 2.5 - 20.0));
        }
        let z = |srv: &Server| srv.mobs.iter().map(|m| m.pos.z).sum::<f64>() / 12.0;
        let (z0, mut max) = (z(&srv), f64::MIN);
        for t in 0..3600 {
            srv.tick = t;
            srv.tick_mobs();
            max = max.max(z(&srv));
            if max > z0 + 10.0 {
                break;
            }
        }
        assert!(max > z0 + 8.0, "le troupeau est alle au sud : {z0} -> {max}");
        let xs: Vec<f64> = srv.mobs.iter().map(|m| m.pos.x).collect();
        assert!(xs.iter().cloned().fold(f64::MIN, f64::max) - xs.iter().cloned().fold(f64::MAX, f64::min) < 40.0);
    }

    /// V9 : trop chasses, les troupeaux ne naissent plus la ; quatre bisons d'elevage les ramenent. La region se
    /// souvient dans la sauvegarde du monde.
    #[test]
    fn les_bisons_disparaissent_et_reviennent() {
        let (mut srv, c) = prairie();
        let _rx = joueur(&mut srv, c, None);
        for k in 0..TROP_CHASSE {
            assert!(!srv.sans_bisons(c), "au bout de {k}");
            srv.bison_tue(1, c);
        }
        assert!(srv.sans_bisons(c) && !srv.sans_bisons(c + Vec3::X * 600.0));
        assert_eq!(srv.world.extra.iter().filter(|x| x.0 == CHASSE).count(), 1);
        // Des sauvages de passage n'y changent rien ; des bisons d'elevage, si.
        let ids: Vec<u32> = (0..LACHER).map(|k| nait(&mut srv, BISON, c + Vec3::new(k as f64 * 2.0, 0.0, 10.0))).collect();
        srv.tick = 200;
        srv.suivi_des_bisons();
        assert!(srv.sans_bisons(c));
        ids.iter().for_each(|id| mob(&mut srv, *id).pet.kept = true);
        srv.suivi_des_bisons();
        assert!(!srv.sans_bisons(c));
        // Le bison d'elevage le reste a la relecture.
        let s = srv.mob_saves().into_iter().find(|s| s.kind == BISON).unwrap();
        let (mut autre, _) = prairie();
        autre.restore_mob(s);
        assert!(autre.mobs[0].pet.kept);
    }

    /// V9 : deux cents bisons ne coutent pas plus que deux cents cerfs du Japon, a un quart pres.
    #[test]
    #[ignore = "une mesure de temps : seule, sur une machine au repos"]
    fn deux_cents_bisons() {
        let mesure = |e: shared::mobs::Espece| {
            let (mut srv, c) = prairie();
            let _rx = joueur(&mut srv, c, None);
            for k in 0..200 {
                nait(&mut srv, e, c + Vec3::new((k % 20) as f64 * 3.5 - 34.0, 0.0, (k / 20) as f64 * 3.5 - 34.0));
            }
            (0..100).for_each(|t| {
                srv.tick = t;
                srv.tick_mobs();
            });
            let t0 = Instant::now();
            for t in 0..600 {
                srv.tick = 100 + t;
                srv.tick_mobs();
            }
            t0.elapsed().as_secs_f64() * 1000.0 / 600.0
        };
        let (cerfs, bisons) = (mesure(mk::COW), mesure(BISON));
        println!("200 cerfs : {cerfs:.3} ms par tick ; 200 bisons : {bisons:.3} ms par tick");
        assert!(bisons < cerfs * 1.25 + 0.2 && bisons < 10.0);
    }

    /// V15 : l'epouvantail ne bouge pas le jour, s'anime si on le frappe, chasse la nuit, fuit la torche.
    #[test]
    fn l_epouvantail() {
        let (mut srv, c) = prairie();
        let _rx = joueur(&mut srv, c, None);
        let e = nait(&mut srv, EPOUVANTAIL, c + Vec3::X * 6.0);
        let ou = |srv: &mut Server| mob(srv, e).pos.distance(c);
        assert!(srv.is_day());
        for _ in 0..80 {
            avance(&mut srv);
        }
        assert!((ou(&mut srv) - 6.0).abs() < 0.3 && mob(&mut srv, e).fire == 0, "fige, et sans bruler au soleil");
        mob(&mut srv, e).hp -= 2.0;
        (0..60).for_each(|_| avance(&mut srv));
        assert!(ou(&mut srv) < 4.0, "frappe, il s'anime : {}", ou(&mut srv));
        srv.time = 0.75;
        assert!(!srv.is_day());
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(TORCH as shared::items::Id, 1));
        (0..80).for_each(|_| avance(&mut srv));
        assert!(ou(&mut srv) > 5.0, "il fuit la torche : {}", ou(&mut srv));
        srv.clients.get_mut(&1).unwrap().inv[0] = None;
        mob(&mut srv, e).pos = c + Vec3::X * 6.0;
        // `avance` ne fait vivre que les creatures : la protection du coup du jour s'efface ici.
        srv.clients.get_mut(&1).unwrap().inv_t = 0.0;
        let avant = srv.clients[&1].hp;
        (0..160).for_each(|_| avance(&mut srv));
        let (d, am, jour, cl) = (ou(&mut srv), mob(&mut srv, e).am, srv.is_day(), &srv.clients[&1]);
        assert!(cl.hp < avant, "la nuit, il frappe : {} PV, avant {avant}, a {d}, {am:?}, jour {jour}, mort {}", cl.hp, cl.dead);
    }

    /// V15 : le hors-la-loi tire et recule ; le jour l'efface.
    #[test]
    fn le_hors_la_loi() {
        let (mut srv, c) = prairie();
        srv.time = 0.75;
        let _rx = joueur(&mut srv, c, None);
        let h = nait(&mut srv, HORS_LA_LOI, c + Vec3::X * 3.0);
        assert!(!mob(&mut srv, h).nob.captain && mob(&mut srv, h).hand.is_some());
        let mut loin: f64 = 0.0;
        let mut tirs = 0;
        for _ in 0..240 {
            srv.tick_mobs();
            loin = loin.max(mob(&mut srv, h).pos.distance(c));
            tirs = tirs.max(srv.projs.len());
        }
        assert!(loin > 4.8 && tirs > 0, "il recule ({loin}) et tire ({tirs})");
        srv.time = 0.25;
        (0..600).for_each(|_| srv.tick_mobs());
        assert!(srv.mobs.iter().all(|m| m.id != h), "le jour l'efface");
    }

    /// V15 : le feu des marais recule devant qui vient ; qui le touche n'y voit plus.
    #[test]
    fn le_feu_des_marais() {
        let (mut srv, c) = prairie();
        srv.time = 0.75;
        let _rx = joueur(&mut srv, c, None);
        let f = nait(&mut srv, FEU_DES_MARAIS, c + Vec3::new(4.0, 1.0, 0.0));
        (0..60).for_each(|_| srv.tick_mobs());
        assert!(mob(&mut srv, f).pos.distance(c) > 7.0);
        mob(&mut srv, f).pos = c + Vec3::Y * 0.8;
        srv.tick_mobs();
        assert!(srv.clients[&1].effects.has(shared::effects::BLINDNESS) && srv.mobs.iter().all(|m| m.id != f));
    }

    /// V15 : trois coups, puis la voute s'eboule ou un filon parait ; pas deux fois de suite.
    #[test]
    fn le_mineur_fantome() {
        let (mut eboule, mut filons) = (0, 0);
        for essai in 0..12 {
            let (mut srv, c) = prairie();
            srv.next_drop += essai * 13;
            // Une galerie sous la roche.
            for (x, z) in (-8..=8).flat_map(|a| (-8..=8).map(move |b| (a, b))) {
                for y in 301..=312 {
                    srv.world.set([x, y, z], if y > 304 || x == -8 || x == 8 || z == -8 || z == 8 { STONE } else { AIR }, 0);
                }
            }
            let _rx = joueur(&mut srv, c, None);
            nait(&mut srv, MINEUR_FANTOME, c + Vec3::X * 5.0);
            for t in 0..200 {
                srv.tick = t;
                srv.tick_mobs();
            }
            let minerai = (-8..=8).flat_map(|x| (-8..=8).flat_map(move |z| (301..=306).map(move |y| [x, y, z]))).filter(|p| srv.world.get(*p).is_some_and(|(b, _)| matches!(b, GOLD_ORE | CUIVRE_NATIF | MINERAI_TURQUOISE | IRON_ORE | COAL_ORE))).count();
            if minerai > 0 {
                filons += 1;
                assert!(minerai <= 4 && srv.mobs.is_empty(), "le mineur s'en va");
            } else {
                eboule += 1;
                assert!(!srv.world.falling.is_empty(), "la voute tombe");
            }
            assert!(srv.mineur_next[&1] >= SILENCE);
        }
        assert!(eboule > 0 && filons > 0, "{eboule} eboulements, {filons} filons");
    }

    /// V15 : autant de monstres une nuit aux USA qu'au Japon, a moitie pres, et les betes d'un pays ne naissent pas dans
    /// l'autre.
    #[test]
    fn la_nuit_est_aussi_dangereuse() {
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
                let _rx = joueur(&mut srv, Vec3::new(x as f64 + 0.5, y as f64 + 1.0, z as f64 + 0.5), None);
                srv.rules.difficulty = shared::rules::NORMAL;
                (srv.time, srv.spawning) = (0.75, true);
                srv.mobs.clear();
                for t in 0..1200 {
                    srv.tick = 1 + t;
                    srv.natural_spawn();
                }
                // Les betes de ferme vivent partout ; les monstres et les betes sauvages, chacun chez soi.
                let ferme = |k| matches!(k, mk::COW | mk::PIG | mk::SHEEP | mk::CHICKEN | mk::UMA);
                for m in &srv.mobs {
                    assert!(m.de_pays() == (dim == USA) || dim == USA && ferme(m.kind), "chacun chez soi : {}", mk::label(m.espece()));
                }
                total += srv.mobs.iter().filter(|m| mk::hostile(m.kind)).count();
            }
            total as f64 / 3.0
        };
        let japon = nuit(JAPON, &|p| p == Pays::Plains || p == Pays::Forest || p == Pays::Meadow || p == Pays::Savanna || p == Pays::Taiga);
        let usa = nuit(USA, &|p| matches!(p, HERBES_HAUTES | HERBES_COURTES | TEXAS));
        println!("monstres en une minute : {japon} au Japon, {usa} aux USA");
        assert!(usa > japon * 0.5 && usa < japon * 1.6, "{usa} contre {japon}");
    }
}
