//! Le kensa et le shiken, les blocs d'epreuve (TestBlock, TestInstanceBlock et le cadre GameTest de Minecraft 26.3) :
//! - deux blocs du createur : poses et ouverts en creatif seulement, incassables hors du creatif, ils ne laissent rien ;
//! - le shiken porte une epreuve : un modele garde par un hinagata, sa rotation, sa duree (100 ticks au depart) et son
//!   temps de mise en place ; « Remettre » repose le modele (la region videe d'abord) au-dessus de lui, « Lancer » le
//!   remet puis lance l'epreuve, « Garder » garde la region comme modele ;
//! - le kensa a quatre modes : « Depart » (au debut de l'epreuve, il bat deux ticks de ki), « Note » (le ki qui
//!   arrive ecrit son message), « Echec » (le ki qui arrive fait echouer l'epreuve, avec son message), « Reussite »
//!   (le ki qui arrive la fait reussir) ;
//! - une epreuve qui n'a ni reussi ni echoue a la fin de sa duree echoue ; le shiken montre son etat (pret, en cours,
//!   reussie, echouee).
use crate::blocks::B;

/// Le kensa, apres le kumiki ; le shiken.
pub const KENSA: B = crate::kumiki::END;
pub const SHIKEN: B = KENSA + 1;
/// Fin (exclue).
pub const END: B = KENSA + 2;

/// Les modes du kensa (bits 0 et 1) ; le bit 2 retient le ki recu, le bit 3 dit qu'il bat.
pub const START: u8 = 0;
pub const LOG: u8 = 1;
pub const FAIL: u8 = 2;
pub const ACCEPT: u8 = 3;
pub const POWERED: u8 = 4;
pub const EMIT: u8 = 8;
pub const MODES: [&str; 4] = ["Départ", "Note", "Échec", "Réussite"];
/// Le battement du kensa de depart, en ticks.
pub const PULSE: u64 = 2;

/// Les etats du shiken (bits 0 et 1).
pub const IDLE: u8 = 0;
pub const RUNNING: u8 = 1;
pub const PASSED: u8 = 2;
pub const FAILED: u8 = 3;
pub const STATES: [&str; 4] = ["prête", "en cours", "réussie", "échouée"];

/// La duree d'une epreuve au depart (TestData.maxTicks), et les bornes.
pub const MAX_TICKS: u32 = 100;
pub const TICKS_LIMIT: u32 = 72_000;

pub fn is(b: B) -> bool {
    (KENSA..END).contains(&b)
}

pub fn mode(m: u8) -> u8 {
    m & 3
}

/// Ce qu'un kensa bat (vers tous ses cotes) : 15 pendant son battement.
pub fn signal(m: u8) -> u8 {
    if m & EMIT != 0 {
        15
    } else {
        0
    }
}

/// L'epreuve d'un shiken (TestInstanceBlockEntity.Data), ecrite en texte sur sa case.
#[derive(Clone, Debug, PartialEq)]
pub struct Trial {
    /// Le modele (un nom de hinagata).
    pub model: String,
    pub rotation: u8,
    pub max_ticks: u32,
    pub setup_ticks: u32,
    /// Le message de la derniere fin.
    pub status: String,
    /// G98 : une epreuve requise (GameTestInstance.required) : son echec fait echouer la serie ; sinon facultative.
    pub required: bool,
}

impl Default for Trial {
    fn default() -> Trial {
        Trial { model: String::new(), rotation: 0, max_ticks: MAX_TICKS, setup_ticks: 0, status: String::new(), required: true }
    }
}

impl Trial {
    pub fn encode(&self) -> String {
        let clean = |s: &str| s.replace(['\n', '\r'], " ");
        let optional = if self.required { "" } else { "\nrequise=0" };
        format!("modele={}\nrotation={}\nduree={}\npreparation={}\netat={}{optional}", clean(&self.model), self.rotation, self.max_ticks, self.setup_ticks, clean(&self.status))
    }

    pub fn decode(text: &str) -> Trial {
        let mut t = Trial::default();
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            match k {
                "modele" => t.model = v.to_string(),
                "rotation" => t.rotation = v.parse::<u8>().unwrap_or(0) & 3,
                "duree" => t.max_ticks = v.parse().unwrap_or(MAX_TICKS),
                "preparation" => t.setup_ticks = v.parse().unwrap_or(0),
                "etat" => t.status = v.to_string(),
                "requise" => t.required = v != "0",
                _ => {}
            }
        }
        t.max_ticks = t.max_ticks.clamp(1, TICKS_LIMIT);
        t.setup_ticks = t.setup_ticks.min(TICKS_LIMIT);
        t.model.truncate(crate::hinagata::MAX_NAME);
        t.status.truncate(crate::hinagata::MAX_NAME);
        t
    }
}

/// L'origine du modele d'un shiken : la case au-dessus de lui.
pub fn origin(pos: [i32; 3]) -> [i32; 3] {
    [pos[0], pos[1] + 1, pos[2]]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks;
    use crate::items as it;

    /// D17e : les deux blocs du createur, le battement, les donnees de l'epreuve.
    #[test]
    fn the_kensa_judges_the_trial() {
        for b in [KENSA, SHIKEN] {
            assert!(it::break_time(b, None).is_none() && blocks::solid(b, 0));
            let mut rng = crate::util::Rng::new(1);
            assert!(it::drops(b, 0, &mut rng).is_empty());
            assert_eq!(crate::signal::push_kind(b, 0), crate::signal::Push::Fixed);
        }
        assert_eq!((it::name(KENSA as it::Id), it::name(SHIKEN as it::Id)), ("Kensa".to_string(), "Shiken".to_string()));
        assert_eq!((signal(START | EMIT), signal(START), signal(ACCEPT | POWERED)), (15, 0, 0));
        let get = |p: [i32; 3]| if p == [1, 0, 0] { (KENSA, START | EMIT) } else { (blocks::AIR, 0) };
        assert_eq!(crate::signal::emit_to(&get, [1, 0, 0], [1, 0, 0]), 15);
        let t = Trial { model: "epreuves/porte".into(), rotation: 2, max_ticks: 0, setup_ticks: 5, status: "ok".into(), required: true };
        let back = Trial::decode(&t.encode());
        assert!(back.required && !Trial::decode(&Trial { required: false, ..t.clone() }.encode()).required);
        assert_eq!((back.model.as_str(), back.rotation, back.max_ticks, back.setup_ticks), ("epreuves/porte", 2, 1, 5));
        assert_eq!(Trial::decode("").max_ticks, MAX_TICKS);
        assert_eq!(origin([3, 4, 5]), [3, 5, 5]);
    }
}
