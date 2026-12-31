//! Le fromage de la Suisse (lot M5 de son plan) : la premiere chaine du jeu ou le temps et le lieu font la valeur.
//!
//! 1. Le lait se trait a son etage (`betes::lait`) : plaine, montagne ou alpage. On y met la presure, a l'etabli.
//! 2. Le **chaudron de cuivre** le chauffe et le brasse, sur son feu : un caille. Il rend le seau.
//! 3. La **presse a fromage** serre le caille : une meule fraiche. Le lait de plaine fait une pate molle, celui de la
//!    montagne un fromage a racler, celui de l'alpage seul la meule d'alpage.
//! 4. Posee en **cave** (sombre, fraiche, en pierre, sur son etagere ou a meme la pierre), la meule murit en jours de
//!    jeu, meme quand personne n'est la : son age se compte sur l'horloge du monde, pas sur ses ticks. Il lui faut du
//!    sel : chaque frottee lui donne une semaine ; oubliee, elle durcit sans se perdre, et ne murit plus avant la
//!    frottee suivante.
//!
//! Les jours en cave sont les vrais (`docs/plan-temps.md`) :
//!
//! | Age | Pate molle | A racler | Alpage | Ce qu'elle donne |
//! |---|---|---|---|---|
//! | jeune | 14 | 90 | 150 | un bon repas simple, elle fond bien |
//! | mi-vieille | 25 | 120 | 270 | elle nourrit longtemps |
//! | vieille | 45 | 180 | 420 | la meilleure pour les echanges |
use crate::apport::*;
use crate::blocks::{self, B};
use crate::craft::{add, add_any, Recipe, ANY_PLANKS, ANY_WOOD_SLAB};
use crate::items::{self, Id, Stack};
use crate::temps::HEURE;
use crate::usa::machines::Recette;
use crate::usa::meubles::Mat;

/// Les recettes des machines du fromage : ce qui entre, ce qui sort, combien, en combien de secondes du monde. Le caille se fait
/// en deux heures, la presse serre toute la nuit.
pub static RECETTES: &[Recette] = &[
    Recette { machine: CHAUDRON_CUIVRE, entre: EMPRESURE_PLAINE, sort: CAILLE_PLAINE, n: 1, temps: 2.0 * HEURE },
    Recette { machine: CHAUDRON_CUIVRE, entre: EMPRESURE_MONTAGNE, sort: CAILLE_MONTAGNE, n: 1, temps: 2.0 * HEURE },
    Recette { machine: CHAUDRON_CUIVRE, entre: EMPRESURE_ALPAGE, sort: CAILLE_ALPAGE, n: 1, temps: 2.0 * HEURE },
    Recette { machine: PRESSE_FROMAGE, entre: CAILLE_PLAINE, sort: MEULE_PLAINE, n: 1, temps: 18.0 * HEURE },
    Recette { machine: PRESSE_FROMAGE, entre: CAILLE_MONTAGNE, sort: MEULE_MONTAGNE, n: 1, temps: 18.0 * HEURE },
    Recette { machine: PRESSE_FROMAGE, entre: CAILLE_ALPAGE, sort: MEULE_ALPAGE, n: 1, temps: 18.0 * HEURE },
];

/// La presse se tourne a la main ; le chaudron veut son feu.
pub fn sans_feu(machine: B) -> bool {
    machine == PRESSE_FROMAGE
}

/// Le seau qu'on vide dans le chaudron revient.
pub fn rendu(entre: Id) -> Option<Id> {
    matches!(entre, EMPRESURE_PLAINE | EMPRESURE_MONTAGNE | EMPRESURE_ALPAGE).then_some(items::BUCKET)
}

// ---------------------------------------------------------------- la meule en cave

/// Les jours en cave de chaque age, de la pate molle a la meule d'alpage ; et ceux qu'une frottee de sel tient.
pub const AGES: [[f64; 3]; 3] = [[14.0, 25.0, 45.0], [90.0, 120.0, 180.0], [150.0, 270.0, 420.0]];
pub const SEL_TIENT: f64 = 7.0;

/// Les jours ou cette meule devient jeune, mi-vieille, vieille.
pub fn ages(b: B) -> [f64; 3] {
    AGES[MEULES.iter().position(|m| *m == b).unwrap_or(0)]
}

/// Les trois meules, de la plaine a l'alpage.
pub const MEULES: [B; 3] = [MEULE_PLAINE, MEULE_MONTAGNE, MEULE_ALPAGE];

pub fn est_meule(b: B) -> bool {
    MEULES.contains(&b)
}

/// Ce qu'on prend d'une meule de cet age (0 fraiche, 1 jeune, 2 mi-vieille, 3 vieille) : la fraiche se repose.
pub fn fromage(b: B, age: u8) -> Option<Id> {
    let k = MEULES.iter().position(|m| *m == b)?;
    let ages = [[PATE_MOLLE_JEUNE, PATE_MOLLE_MI_VIEILLE, PATE_MOLLE_VIEILLE], [RACLER_JEUNE, RACLER_MI_VIEUX, RACLER_VIEUX], [ALPAGE_JEUNE, ALPAGE_MI_VIEILLE, ALPAGE_VIEILLE]];
    Some(if age == 0 { b as Id } else { ages[k][(age.min(3) - 1) as usize] })
}

/// La meta d'une meule posee : son sens (bits 0-1, comme un meuble), son age (bits 2-3), durcie (bit 4).
pub const DURCIE: u8 = 16;

pub fn meta(sens: u8, age: u8, durcie: bool) -> u8 {
    sens & 3 | (age.min(3) << 2) | if durcie { DURCIE } else { 0 }
}

pub fn age_de(m: u8) -> u8 {
    m >> 2 & 3
}

/// Ce que montre une meule : la croute de son age, ou celle d'une meule durcie.
pub fn etat(m: u8) -> u8 {
    if m & DURCIE != 0 { 4 } else { age_de(m) }
}

/// Une meule cassee rend le fromage de son age.
pub fn rend(b: B, m: u8) -> Option<Vec<Stack>> {
    est_meule(b).then(|| vec![Stack::new(fromage(b, age_de(m)).unwrap_or(b as Id), 1)])
}

/// L'affinage d'une meule posee, en jours de jeu (l'horloge du monde : `jour + heure`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Meule {
    /// Jusqu'ou l'affinage est compte.
    pub depuis: f64,
    /// Les jours d'affinage deja faits.
    pub mur: f64,
    /// La derniere frottee de sel.
    pub sel: f64,
}

impl Meule {
    /// Une meule qu'on pose : elle sort de la presse salee.
    pub fn posee(maintenant: f64) -> Meule {
        Meule { depuis: maintenant, mur: 0.0, sel: maintenant }
    }

    /// Compte l'affinage jusqu'a `maintenant`. En cave, la meule murit tant que son sel tient ; hors de la cave, rien.
    /// Ce qui s'est passe sans personne compte comme le reste.
    pub fn avance(&mut self, maintenant: f64, en_cave: bool) {
        if en_cave {
            let fin = maintenant.min(self.sel + SEL_TIENT);
            self.mur += (fin - self.depuis).max(0.0);
        }
        self.depuis = self.depuis.max(maintenant);
    }

    /// Une frottee de sel (apres `avance`).
    pub fn saler(&mut self, maintenant: f64) {
        self.sel = maintenant;
    }

    pub fn age(&self, b: B) -> u8 {
        ages(b).iter().filter(|j| self.mur >= **j - 1e-9).count() as u8
    }

    /// Son sel ne tient plus : elle durcit.
    pub fn durcie(&self, maintenant: f64) -> bool {
        maintenant > self.sel + SEL_TIENT + 1e-6
    }
}

// ---------------------------------------------------------------- les boites

/// Les boites des blocs du fromage, en seiziemes, faces a +z (voir `usa::meubles`) : `etat`, le feu du chaudron ou
/// la croute de la meule.
pub fn boites(b: B, etat: u8) -> Option<Vec<([f32; 6], Mat)>> {
    use Mat::*;
    let fer = Bloc(blocks::IRON_BLOCK);
    let mut v = Vec::new();
    match b {
        // Le chaudron sur son trepied ; dessous, son feu quand il chauffe.
        CHAUDRON_CUIVRE => {
            v.extend([([2.0, 0.0, 2.0, 3.5, 5.0, 3.5], fer), ([12.5, 0.0, 2.0, 14.0, 5.0, 3.5], fer), ([7.25, 0.0, 12.5, 8.75, 5.0, 14.0], fer)]);
            v.extend([([3.0, 4.0, 3.0, 13.0, 5.0, 13.0], Soi(0)), ([2.0, 5.0, 2.0, 14.0, 12.0, 14.0], Soi(0)), ([1.5, 12.0, 1.5, 14.5, 13.0, 14.5], Soi(0))]);
            v.extend([([3.0, 11.5, 3.0, 13.0, 11.5, 13.0], Soi(2)), ([0.5, 10.0, 7.5, 1.5, 14.0, 8.5], fer), ([14.5, 10.0, 7.5, 15.5, 14.0, 8.5], fer), ([0.5, 14.0, 7.5, 15.5, 15.0, 8.5], fer)]);
            if etat & crate::ro::LIT != 0 {
                v.push(([4.5, 0.0, 4.5, 11.5, 3.5, 11.5], Soi(1)));
            }
        }
        // La presse : un plateau, deux montants, la traverse et sa vis ; le moule cercle de toile au milieu.
        PRESSE_FROMAGE => v.extend([
            ([0.0, 0.0, 1.0, 16.0, 2.0, 15.0], Soi(0)),
            ([1.0, 2.0, 6.5, 3.0, 15.0, 9.5], Soi(0)),
            ([13.0, 2.0, 6.5, 15.0, 15.0, 9.5], Soi(0)),
            ([0.5, 13.0, 6.0, 15.5, 15.5, 10.0], Soi(0)),
            ([4.0, 2.0, 4.0, 12.0, 7.0, 12.0], Soi(1)),
            ([4.5, 7.0, 4.5, 11.5, 8.5, 11.5], Soi(0)),
            ([7.25, 8.5, 7.25, 8.75, 16.0, 8.75], fer),
            ([4.0, 15.0, 7.5, 12.0, 16.0, 8.5], fer),
        ]),
        // L'etagere : quatre montants et trois planches ; on pose les meules dessus.
        ETAGERE_CAVE => {
            for (x, z) in [(0.0f32, 0.0f32), (14.5, 0.0), (0.0, 14.5), (14.5, 14.5)] {
                v.push(([x, 0.0, z, x + 1.5, 16.0, z + 1.5], Soi(0)));
            }
            v.extend([0.5f32, 7.0, 14.5].map(|y| ([0.0, y, 0.0, 16.0, y + 1.5, 16.0], Soi(0))));
        }
        // Une meule : un disque bas, sa croute a son age.
        _ if est_meule(b) => v.extend([([2.0, 0.0, 3.0, 14.0, 5.0, 13.0], Soi(etat.min(4))), ([3.0, 0.0, 2.0, 13.0, 5.0, 14.0], Soi(etat.min(4)))]),
        _ => return None,
    }
    Some(v)
}

// ---------------------------------------------------------------- l'etabli et le four

/// Les recettes du fromage et des champs.
pub fn recettes(v: &mut Vec<Recipe>) {
    // La presure : une caillette salee (de la viande et du sel), comme on la faisait.
    add_any(v, &[items::RAW_MEAT, SEL], PRESURE, 4);
    add_any(v, &[BOEUF_CRU, SEL], PRESURE, 4);
    for (lait, empresure) in [(LAIT_PLAINE, EMPRESURE_PLAINE), (LAIT_MONTAGNE, EMPRESURE_MONTAGNE), (LAIT_ALPAGE, EMPRESURE_ALPAGE), (items::MILK_BUCKET, EMPRESURE_PLAINE)] {
        add_any(v, &[lait, PRESURE], empresure, 1);
    }
    add(v, &["C C", "CCC", "I I"], &[('C', items::COPPER_INGOT), ('I', items::IRON_INGOT)], CHAUDRON_CUIVRE as Id, 1);
    add(v, &["SIS", "P P", "PPP"], &[('S', ANY_WOOD_SLAB), ('I', items::IRON_INGOT), ('P', ANY_PLANKS)], PRESSE_FROMAGE as Id, 1);
    add(v, &["SPS", "S S", "SPS"], &[('S', items::STICK), ('P', ANY_WOOD_SLAB)], ETAGERE_CAVE as Id, 1);
}

/// Ce que le four fait des matieres de la Suisse.
pub fn cuit(id: Id) -> Option<Id> {
    (id == POMME_DE_TERRE).then_some(POMME_DE_TERRE_CUITE)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rien de la ferme suisse n'est introuvable : chaque objet se fabrique, se trait, se tond, se recolte ou se casse.
    #[test]
    fn rien_de_la_ferme_n_est_introuvable() {
        let mut rng = crate::util::Rng::new(3);
        let mut trouve: std::collections::HashSet<Id> = crate::craft::recipes().iter().map(|r| r.out).collect();
        trouve.extend(RECETTES.iter().map(|r| r.sort));
        trouve.extend(crate::apport::objets().filter_map(|id| (crate::suisse::NATION.cuit)(id)));
        trouve.extend(crate::suisse::cuisine::RECETTES.iter().map(|r| r.sort));
        // La raclette se racle a la demi-meule, le billet se prend au guichet, le reste recompense une quete (G14).
        trouve.extend([RACLETTE, BILLET_MONTAGNE, CHAUDRON_EMIGRANT, MONTRE_TRAITE]);
        // Les cinq objets d'or se gagnent une fois par personne (M13).
        trouve.extend([ARBALETE_TELL, ESCARBOUCLE, PIERRE_DRAGON, CORNE_ROLLIBOCK, CLEF_HORLOGER]);
        // La monnaie, que paient les habitants.
        trouve.insert(crate::suisse::NATION.monnaie);
        let sb = &crate::suisse::betes::BETES_DE_FERME;
        for e in (0..sb.len() as u32).map(|k| crate::suisse::betes::FERME + k) {
            trouve.extend([0, 50, 200].map(|h| crate::ferme::lait(e, h)));
            trouve.extend(crate::ferme::toison(e));
        }
        for b in crate::apport::blocs().filter(|b| crate::apport::neuf(*b).is_some_and(|n| n.pays == "suisse")) {
            for m in 0..32 {
                for _ in 0..8 {
                    trouve.extend(crate::usa::mines::rend(b, m, &mut rng, 0).iter().map(|x| x.id));
                }
            }
        }
        for id in crate::apport::objets().filter(|id| crate::apport::objet_de(*id).is_some_and(|o| o.pays == "suisse")) {
            assert!(trouve.contains(&id), "{} est introuvable", crate::items::name(id));
        }
    }

    /// M5 : du lait a la meule, et chaque lait a la sienne ; seul l'alpage donne la meule d'alpage.
    #[test]
    fn du_lait_a_la_meule() {
        let r = crate::craft::recipes();
        for (lait, meule) in [(LAIT_PLAINE, MEULE_PLAINE), (LAIT_MONTAGNE, MEULE_MONTAGNE), (LAIT_ALPAGE, MEULE_ALPAGE)] {
            let e = r.iter().find(|x| crate::craft::ingredients(x).iter().any(|i| i.0 == lait)).expect("la presure").out;
            let caille = crate::ro::donne(CHAUDRON_CUIVRE, e).unwrap();
            assert_eq!(crate::usa::machines::rendu(e), Some(items::BUCKET));
            let presse = crate::ro::donne(PRESSE_FROMAGE, caille.0).unwrap();
            assert_eq!(presse.0, meule as Id);
            assert_eq!(items::place_block(presse.0), Some(meule));
            assert_eq!(fromage(meule, 3).map(|f| f == ALPAGE_VIEILLE), Some(meule == MEULE_ALPAGE));
        }
        assert!(crate::usa::machines::sans_feu(PRESSE_FROMAGE) && !crate::usa::machines::sans_feu(CHAUDRON_CUIVRE));
        assert!(crate::ro::donne(CHAUDRON_CUIVRE, items::MILK_BUCKET).is_none(), "sans presure, pas de caille");
        assert_eq!(crate::craft::smelt(POMME_DE_TERRE), Some(POMME_DE_TERRE_CUITE));
    }

    /// Les ages d'une pate molle : deux semaines, vingt-cinq jours, quarante-cinq ; le sel tient une semaine, puis elle durcit sans
    /// se perdre ni murir. La meule d'alpage prend cinq mois, neuf, quatorze.
    #[test]
    fn la_meule_murit_a_l_horloge() {
        let b = MEULE_PLAINE;
        let mut m = Meule::posee(10.0);
        m.avance(16.0, true);
        assert_eq!((m.age(b), m.durcie(16.0)), (0, false));
        // Hors de la cave, rien ne se compte.
        m.saler(16.0);
        m.avance(18.0, false);
        assert_eq!(m.mur, 6.0);
        // Le sel n'a tenu que jusqu'au jour 23 : oubliee jusqu'au jour 60, elle a durci.
        m.avance(60.0, true);
        assert_eq!((m.mur, m.age(b), m.durcie(60.0)), (11.0, 0, true));
        // Salee a temps, elle va jusqu'au bout.
        let (mut j, mut vus) = (60.0, Vec::new());
        while m.age(b) < 3 {
            m.saler(j);
            assert!(!m.durcie(j + 0.5));
            j += 1.0;
            m.avance(j, true);
            if vus.last() != Some(&m.age(b)) {
                vus.push(m.age(b));
            }
        }
        assert_eq!((vus, j), (vec![0, 1, 2, 3], 94.0));
        // L'horloge qui recule (un monde rouvert) ne retire rien.
        m.avance(20.0, true);
        assert_eq!(m.mur, 45.0);
        // A quarante-cinq jours, une meule d'alpage est encore toute jeune.
        assert_eq!((m.age(MEULE_ALPAGE), ages(MEULE_ALPAGE)[0]), (0, 150.0));
        // Ce qu'on en prend.
        for b in MEULES {
            assert_eq!(rend(b, meta(1, 0, false)), Some(vec![Stack::new(b as Id, 1)]));
            let vieille = rend(b, meta(2, 3, true)).unwrap()[0].id;
            assert!(items::meal(vieille).is_some() && items::meal(fromage(b, 1).unwrap()).is_some());
            assert_eq!((age_de(meta(3, 2, true)), etat(meta(3, 2, true)), etat(meta(0, 2, false))), (2, 4, 2));
        }
        assert!(rend(ETAGERE_CAVE, 0).is_none());
    }
}
