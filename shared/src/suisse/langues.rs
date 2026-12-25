//! Les quatre langues du pays (lot G11) : le salut, l'enseigne et le nom d'un village suivent
//! l'aire de sa langue (voir `regions`). Le jeu reste en
//! francais, en anglais ou en japonais : ces mots-ci ne sont que du decor, et le jeu dit ce qu'ils veulent dire.
//!
//! A RELIRE par une personne par langue, le romanche et le suisse allemand surtout : `RELUES` dit lesquelles le sont.
use super::contrees::*;
pub use super::regions::Langue;
use crate::gen::{Pays, Seed};
use crate::util::hash;
use crate::villages::Village;

use Langue::*;

pub const TOUTES: [Langue; 4] = [Francais, Allemand, Romanche, Italien];
/// Les langues qu'une personne qui les parle a relues.
pub const RELUES: &[Langue] = &[];

impl Langue {
    /// Son nom, tel que le jeu le dit.
    pub fn nom(self) -> &'static str {
        ["français", "suisse allemand", "romanche", "italien"][self as usize]
    }

    /// La cle de sa ligne dans le carnet.
    pub fn cle(self) -> &'static str {
        ["langue_francaise", "langue_allemande", "langue_romanche", "langue_italienne"][self as usize]
    }
}

pub fn ici(seed: Seed, x: i32, z: i32) -> Langue {
    super::regions::lieu(seed, x, z).langue
}

/// Une autre langue parlee tout pres, s'il y en a une.
fn voisine(seed: Seed, x: i32, z: i32) -> Option<Langue> {
    let l = ici(seed, x, z);
    [[260, 0], [-260, 0], [0, 260], [0, -260]].iter().map(|d| ici(seed, x + d[0], z + d[1])).find(|v| *v != l)
}

/// Les langues que parle l'habitant `g` : celle du lieu ; pres d'une limite, un sur quatre en parle deux.
pub fn parlees(seed: Seed, x: i32, z: i32, g: u32) -> (Langue, Option<Langue>) {
    (ici(seed, x, z), voisine(seed, x, z).filter(|_| hash(g as i32, 0x1A4, 0, 7) % 4 == 0))
}

/// Un salut a cette heure du jour (de 0 a 24 000, depuis l'aube) : le mot, et ce qu'il veut dire.
pub fn salut(l: Langue, p: Pays, heure: f64, g: u32) -> (&'static str, &'static str) {
    let soir = (11_000.0..23_000.0).contains(&heure);
    let k = g as usize;
    match (l, soir) {
        (Francais, false) => [("Bonjour", "Bonjour"), ("Salut", "Salut"), ("Bonjour à vous", "Bonjour")][k % 3],
        (Francais, true) => ("Bonsoir", "Bonsoir"),
        // Le salut de l'Emmental et de la Plaine noire n'est pas celui des autres.
        (Allemand, false) if matches!(p, EMMENTAL | PLAINE_NOIRE) => ("Grüessech", "Bonjour"),
        (Allemand, false) => [("Grüezi", "Bonjour"), ("Grüezi mitenand", "Bonjour à tous"), ("Hoi", "Salut")][k % 3],
        (Allemand, true) => ("Guete Abig", "Bonsoir"),
        (Romanche, false) => [("Allegra", "Bonjour"), ("Bun di", "Bonjour")][k % 2],
        (Romanche, true) => ("Buna saira", "Bonsoir"),
        (Italien, false) => [("Buongiorno", "Bonjour"), ("Salve", "Salut")][k % 2],
        (Italien, true) => ("Buonasera", "Bonsoir"),
    }
}

/// Une enseigne ecrite en francais, dans la langue du lieu. Ce que la table ne connait pas reste en francais.
pub fn enseigne(l: Langue, fr: &'static str) -> &'static str {
    let k = match l {
        Francais => return fr,
        Allemand => 1,
        Romanche => 2,
        Italien => 3,
    };
    ENSEIGNES.iter().find(|e| e[0] == fr).map_or(fr, |e| e[k])
}

/// En francais, en allemand, en romanche, en italien.
static ENSEIGNES: &[[&str; 4]] = &[
    ["AUBERGE", "GASTHAUS", "USTARIA", "LOCANDA"],
    ["BOULANGERIE", "BÄCKEREI", "FURNARIA", "PANETTERIA"],
    ["BRODERIES", "STICKEREI", "BRODARIA", "RICAMI"],
    ["BUREAU DES GUIDES", "BERGFÜHRER", "GUIDS", "GUIDE ALPINE"],
    ["BUVETTE", "WIRTSCHAFT", "USTARIA", "GROTTO"],
    ["CAVE", "KELLER", "TSCHALER", "CANTINA"],
    ["CAVEAU", "KELLER", "TSCHALER", "CANTINA"],
    ["CHOCOLATERIE", "SCHOKOLADE", "TSCHIGULATTA", "CIOCCOLATO"],
    ["CHOCOLATS", "SCHOKOLADE", "TSCHIGULATTA", "CIOCCOLATO"],
    ["CONFISERIE", "KONDITOREI", "PASTIZARIA", "PASTICCERIA"],
    ["CONFISEUR", "KONDITOREI", "PASTIZARIA", "PASTICCERIA"],
    ["CRISTAUX", "KRISTALLE", "CRISTALS", "CRISTALLI"],
    ["DENTELLES", "SPITZEN", "PIZS", "PIZZI"],
    ["DOUANE", "ZOLL", "DUANA", "DOGANA"],
    ["FORESTIER", "FÖRSTER", "SELVICULTUR", "FORESTALE"],
    ["FROMAGERIE", "KÄSEREI", "CHASCHARIA", "CASEIFICIO"],
    ["FROMAGES", "KÄSE", "CHASCHIEL", "FORMAGGI"],
    ["GARE", "BAHNHOF", "STAZIUN", "STAZIONE"],
    ["GUIDES", "BERGFÜHRER", "GUIDS", "GUIDE"],
    ["HORLOGERIE", "UHRMACHER", "URARIA", "OROLOGIAIO"],
    ["HÔTEL", "HOTEL", "HOTEL", "ALBERGO"],
    ["LAITERIE", "MOLKEREI", "LATGIRIA", "LATTERIA"],
    ["MENUISERIE", "SCHREINEREI", "SCRINARIA", "FALEGNAME"],
    ["MINÉRAUX", "MINERALIEN", "MINERALS", "MINERALI"],
    ["MONTRES", "UHREN", "URAS", "OROLOGI"],
    ["MOULIN", "MÜHLE", "MULIN", "MULINO"],
    ["OUVERT", "OFFEN", "AVERT", "APERTO"],
    ["PAIN DE SEIGLE", "ROGGENBROT", "PAUN DA SEGAL", "PANE DI SEGALE"],
    ["PÊCHERIE", "FISCHEREI", "PESTGARIA", "PESCHERIA"],
    ["POSTE", "POST", "POSTA", "POSTA"],
    ["PRESSOIR", "TROTTE", "TORTGEL", "TORCHIO"],
    ["SCIERIE", "SÄGEREI", "RESGIA", "SEGHERIA"],
    ["SCULPTURE", "SCHNITZEREI", "ENTAGL", "INTAGLIO"],
    ["SKIS", "SKI", "SKIS", "SCI"],
    ["SKIS ET LUGES", "SKI UND SCHLITTEN", "SKIS E SCHLITTAS", "SCI E SLITTE"],
    ["TONNELIER", "KÜFER", "BUTTER", "BOTTAIO"],
    ["VACHER", "SENNEREI", "SIGNUN", "ALPIGIANO"],
    ["ÉBÉNISTE", "SCHREINEREI", "SCRINARI", "EBANISTA"],
    ["ÉPICERIE", "LADEN", "BUTIA", "ALIMENTARI"],
];

/// Un nom de village invente, dans la langue du lieu, fait de mots du terrain.
pub fn nom_du_village(seed: Seed, v: &Village) -> String {
    let (x, z) = (v.site[0], v.site[2]);
    let g = hash(x, 0x4E03, z, seed.n);
    let t = |l: &[&'static str], k: u32| l[(k as usize) % l.len()];
    let (a, b) = (g & 0xFFFF, g >> 16);
    match ici(seed, x, z) {
        Francais => format!("{}{}", t(&["Combe", "Roche", "Fontaine", "Vigne", "Tour", "Croix", "Grange", "Source"], a), t(&["belle", "longue", "claire", "vieille", "blanche", "neuve", "haute", "fleurie"], b)),
        Allemand => format!("{}{}", t(&["Ober", "Unter", "Hinter", "Vorder", "Alt", "Neu", "Lang", "Schön"], a), t(&["matt", "egg", "tannen", "ried", "stein", "brunn", "linden", "moos"], b)),
        Romanche => format!("{} {}", t(&["Val", "Prada", "Riva", "Punt", "Alp", "Crusch", "Funtauna"], a), t(&["Sura", "Sutta", "Alva", "Gronda", "Cotschna", "Nova", "Bella"], b)),
        Italien => format!("{} {}", t(&["Borgo", "Ponte", "Sasso", "Campo", "Monte", "Bosco"], a), t(&["Vecchio", "Alto", "Chiaro", "Nuovo", "Grande", "Fiorito"], b)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// G11 : les quatre langues se parlent, chaque enseigne a ses quatre mots et tient sur un panneau.
    #[test]
    fn quatre_langues_au_pays() {
        let seed = crate::terre::graine(Seed::current(7), crate::terre::SUISSE);
        let mut vus = std::collections::HashMap::new();
        let mut deux = 0;
        for v in crate::villages::villes(seed, -5000, -3000, 5000, 7000) {
            let l = ici(seed, v.site[0], v.site[2]);
            vus.entry(l).or_insert_with(Vec::new).push(nom_du_village(seed, &v));
            deux += (0..8).filter(|g| parlees(seed, v.site[0], v.site[2], *g).1.is_some()).count();
        }
        println!("{:?}", vus.iter().map(|(l, v)| (l.nom(), v.len(), v[0].clone())).collect::<Vec<_>>());
        assert_eq!(vus.len(), 4);
        assert!(deux > 0, "personne ne parle deux langues");
        for e in ENSEIGNES {
            assert!(e.iter().all(|m| !m.is_empty() && m.chars().count() <= 18), "{e:?}");
        }
        for l in TOUTES {
            for h in [1000.0, 13_000.0] {
                assert!(!salut(l, EMMENTAL, h, 1).0.is_empty());
            }
        }
        assert_eq!(enseigne(Allemand, "FROMAGERIE"), "KÄSEREI");
        // Une enseigne deja ecrite dans la langue du lieu reste comme elle est.
        assert_eq!(enseigne(Italien, "GROTTO"), "GROTTO");
        assert!(RELUES.len() <= 4);
    }
}
