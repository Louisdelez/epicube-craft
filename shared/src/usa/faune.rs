//! Le caractere et le climat des betes sauvages des USA (lots V10 a V14) : qui fuit, qui charge, qui chasse qui, comment
//! elle nage, et ou elle fait des petits. Les gestes sont dans `server::mobs::faune`.
use crate::planete::especes;
use super::betes::*;
use crate::gen::Pays;
use crate::mobs::Espece;

/// Ce que montre une bete (son etat, `ServerMsg::MobState`).
pub mod geste {
    /// Couchee sur le flanc (l'opossum fait le mort).
    pub const COUCHE: i16 = 1;
    /// La queue levee qui tremble (la moufette, le crotale).
    pub const QUEUE: i16 = 2;
    /// Sur le dos, dans l'eau (la loutre).
    pub const DOS: i16 = 3;
    /// Dressee (le chien de prairie, l'ours).
    pub const DRESSE: i16 = 4;
    /// Elle asperge (la moufette).
    pub const NUAGE: i16 = 5;
    /// Rentree dans sa carapace.
    pub const RENTRE: i16 = 6;
    /// Elle souffle a la surface (la baleine).
    pub const SOUFFLE: i16 = 7;
    /// Ailes tendues, sans battre (le pygargue, le condor).
    pub const PLANE: i16 = 8;
    /// Appuye contre un arbre, il dort (le hugag).
    pub const ADOSSE: i16 = 9;
    /// Elle danse en tournant (le chat-cactus).
    pub const DANSE: i16 = 10;
    /// Il leve ce qui frappe (le Marteau a vapeur, l'automate), puis l'abat.
    pub const LEVE: i16 = 11;
    pub const ABAT: i16 = 12;
    /// A bout de souffle : c'est le moment de frapper (les boss).
    pub const EPUISE: i16 = 13;
    /// Il pleure (le squonk), il crie (le Diable).
    pub const PLEURE: i16 = 14;
}

/// Ou elle nage.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Niveau {
    Surface,
    Entre,
    Fond,
}

/// Le caractere d'une bete.
#[derive(Clone, Copy, Debug)]
pub struct Caractere {
    /// Elle fuit qui approche a moins de tant de blocs (0 : jamais).
    pub fuite: f64,
    /// Elle charge qui approche a moins de tant de blocs (0 : jamais), la nuit seulement si `nuit`.
    pub approche: f64,
    pub nuit: bool,
    /// Frappee, elle se retourne ; mere, elle defend ses petits.
    pub riposte: bool,
    /// Un coup, et elle en reste la.
    pub une_fois: bool,
    /// La force de son coup, et son pas quand elle charge.
    pub recul: f64,
    pub charge: f64,
    pub chasse: &'static [Espece],
    /// Dans l'eau : sa vitesse a la nage et a pied (0 : elle ne sort pas), en blocs par seconde.
    pub allure: (f64, f64),
    /// Elle marche au fond.
    pub fond: bool,
    /// La part de ses promenades qu'elle fait sur la rive, et jusqu'ou elles vont.
    pub rive: f64,
    pub loin: i32,
    pub niveau: Niveau,
}

pub(crate) const CALME: Caractere = Caractere { fuite: 0.0, approche: 0.0, nuit: false, riposte: false, une_fois: false, recul: 6.0, charge: 1.6, chasse: &[], allure: (0.0, 0.0), fond: false, rive: 0.3, loin: 10, niveau: Niveau::Entre };

/// Le caractere de cette bete.
pub fn de(e: Espece) -> Caractere {
    let e = especes::corps(e);
    if let Some(c) = especes::caractere(e) {
        return c;
    }
    let fuit = |fuite| Caractere { fuite, ..CALME };
    match e {
        ANTILOPE => fuit(14.0),
        CERF_DE_VIRGINIE => fuit(10.0),
        WAPITI => fuit(9.0),
        MOUFLON => Caractere { riposte: true, une_fois: true, recul: 12.0, charge: 1.9, ..fuit(8.0) },
        CHIEN_DE_PRAIRIE => fuit(6.0),
        DINDON_SAUVAGE => fuit(7.0),
        GEOCOUCOU => Caractere { chasse: &[CROTALE], ..fuit(6.0) },
        COYOTE => Caractere { chasse: &[CHIEN_DE_PRAIRIE, POULE, DINDON_SAUVAGE], riposte: true, une_fois: true, ..fuit(9.0) },
        RATON => fuit(4.0),
        TATOU | OPOSSUM => fuit(3.0),
        OURS_NOIR => Caractere { riposte: true, charge: 1.7, recul: 8.0, ..fuit(7.0) },
        GRIZZLY => Caractere { approche: 6.5, riposte: true, charge: 2.0, recul: 10.0, chasse: &[SAUMON_DES_LACS], ..CALME },
        ORIGNAL => Caractere { approche: 4.5, riposte: true, charge: 1.9, recul: 15.0, une_fois: true, ..CALME },
        PUMA => Caractere { approche: 15.0, nuit: true, riposte: true, charge: 2.1, chasse: &[CERF_DE_VIRGINIE, MOUFLON, CHIEN_DE_PRAIRIE], ..fuit(11.0) },
        CROTALE => Caractere { recul: 2.0, ..CALME },
        CASTOR => Caractere { allure: (2.6, 1.4), rive: 0.35, niveau: Niveau::Surface, ..CALME },
        ALLIGATOR => Caractere { approche: 7.0, riposte: true, recul: 5.0, charge: 1.8, allure: (2.4, 1.7), rive: 0.35, niveau: Niveau::Surface, ..CALME },
        TORTUE_HAPPEUSE => Caractere { approche: 1.6, riposte: true, une_fois: true, recul: 3.0, allure: (1.6, 0.8), rive: 0.25, niveau: Niveau::Fond, ..CALME },
        HOMARD => Caractere { riposte: true, une_fois: true, recul: 2.0, allure: (1.1, 0.5), fond: true, rive: 0.0, niveau: Niveau::Fond, loin: 7, ..CALME },
        CRABE_BLEU => Caractere { riposte: true, une_fois: true, recul: 2.0, allure: (1.5, 1.4), fond: true, rive: 0.3, niveau: Niveau::Fond, loin: 7, ..CALME },
        LOUTRE => Caractere { allure: (3.2, 1.5), rive: 0.1, niveau: Niveau::Surface, chasse: &[CRABE_BLEU], ..CALME },
        OTARIE => Caractere { allure: (4.5, 1.4), rive: 0.45, niveau: Niveau::Entre, loin: 16, ..CALME },
        LAMANTIN => Caractere { allure: (1.2, 0.0), rive: 0.0, loin: 14, ..CALME },
        BALEINE => Caractere { allure: (2.6, 0.0), rive: 0.0, loin: 30, ..CALME },
        BALEINE_BLANCHE => Caractere { recul: 16.0, allure: (5.0, 0.0), rive: 0.0, loin: 30, ..CALME },
        JACKALOPE => fuit(9.0),
        SQUONK => Caractere { charge: 1.3, ..fuit(7.0) },
        SPLINTERCAT => Caractere { riposte: true, une_fois: true, recul: 9.0, charge: 1.9, ..CALME },
        CHAT_CACTUS => Caractere { riposte: true, une_fois: true, recul: 3.0, ..fuit(4.0) },
        BIGFOOT => fuit(30.0),
        WAMPUS => Caractere { recul: 6.0, ..CALME },
        CAVALIER => Caractere { recul: 12.0, ..CALME },
        AUTOMATE => Caractere { recul: 11.0, ..CALME },
        MARTEAU_VAPEUR => Caractere { recul: 13.0, ..CALME },
        PYGARGUE => Caractere { chasse: &[SILURE, PERCHE_NOIRE, SAUMON_DES_LACS], ..CALME },
        // Les betes sauvages des autres pays et de la Terre ont leur caractere a elles.
        e => crate::suisse::faune::de(e).unwrap_or_else(|| crate::planete::faune::de(e)),
    }
}

/// Celles que le serveur mene a sa facon : qui nagent, qui volent.
pub fn nageuse(e: Espece) -> bool {
    let e = especes::corps(e);
    especes::nageuse(e) || matches!(e, CASTOR | ALLIGATOR | TORTUE_HAPPEUSE | HOMARD | CRABE_BLEU | LOUTRE | OTARIE | LAMANTIN | BALEINE | BALEINE_BLANCHE) || crate::planete::faune::nageuse(e) || crate::suisse::faune::nageuse(e)
}

pub fn volante(e: Espece) -> bool {
    let e = especes::corps(e);
    especes::volante(e) || matches!(e, PYGARGUE | CONDOR | LUCIOLE | MONARQUE | COLIBRI | DIABLE_JERSEY | SNALLYGASTER | HOMME_PAPILLON) || crate::planete::faune::volante(e) || crate::suisse::faune::volante(e) || crate::suisse::betes::legende_ailee(e)
}

/// Celles qui vont de fleur en fleur, comme le colibri.
pub fn butineuse(e: Espece) -> bool {
    let e = especes::corps(e);
    e == COLIBRI || crate::suisse::faune::butineuse(e) || crate::planete::faune::butineuse(e)
}

/// Une creature de legende (V16 a V19) : sa conduite est dans `server::mobs::legendes`.
pub fn legende(e: Espece) -> bool {
    let e = especes::corps(e);
    (JACKALOPE..=MARTEAU_VAPEUR).contains(&e) || crate::suisse::betes::de_legende(e) || e == crate::suisse::betes::SERVANTE
}

/// Un boss, dont la barre de vie se montre.
pub fn boss(e: Espece) -> bool {
    let e = especes::corps(e);
    matches!(e, BALEINE_BLANCHE | MARTEAU_VAPEUR) || crate::suisse::betes::boss(e)
}

/// Les poissons : ils vont comme le saba ou le sake.
pub fn poisson(e: Espece) -> bool {
    let e = especes::corps(e);
    especes::poisson(e) || matches!(e, SILURE | PERCHE_NOIRE | SAUMON_DES_LACS) || crate::suisse::faune::poisson(e) || crate::planete::faune::poisson(e)
}

/// Une bete sauvage : elle ne mange que ce que dit sa fiche, et a ses gestes a elle.
pub fn sauvage(e: Espece) -> bool {
    e > HABITANT && crate::betes::fiche(e).is_some() && !poisson(e) && e != PIRATE && !crate::betes::habitant(e)
}

/// Elle ne mange que ce que dit sa fiche, pas ce que mange sa base.
pub fn propre(e: Espece) -> bool {
    e > HABITANT && crate::betes::fiche(e).is_some() && !crate::betes::habitant(e)
}

/// Le climat ou elle fait des petits (lot V14) : temperatures, puis humidite. Rien : partout.
pub fn climat(e: Espece) -> Option<((f32, f32), (f32, f32))> {
    Some(match e {
        BISON => ((0.2, 1.1), (0.15, 1.0)),
        ANTILOPE | CHIEN_DE_PRAIRIE => ((0.2, 1.4), (0.0, 0.6)),
        CERF_DE_VIRGINIE | RATON | OPOSSUM | MOUFETTE | DINDON_SAUVAGE => ((0.2, 1.1), (0.2, 1.0)),
        OURS_NOIR => ((0.1, 0.95), (0.35, 1.0)),
        GRIZZLY | WAPITI | ORIGNAL => ((-1.0, 0.65), (0.25, 1.0)),
        MOUFLON => ((-1.0, 2.0), (0.0, 0.75)),
        TATOU => ((0.6, 3.0), (0.0, 1.0)),
        CROTALE | GEOCOUCOU | TORTUE_DU_DESERT | CONDOR => ((0.6, 3.0), (0.0, 0.6)),
        ALLIGATOR | LAMANTIN => ((0.7, 2.0), (0.4, 1.0)),
        CASTOR => ((-0.1, 0.9), (0.3, 1.0)),
        LUCIOLE | MONARQUE => ((0.4, 1.2), (0.3, 1.0)),
        _ => return crate::suisse::faune::climat(e),
    })
}

/// Fait-elle des petits dans cette contree ? Sinon, ce qu'on en dit.
pub fn s_y_plait(e: Espece, p: Pays) -> Result<(), &'static str> {
    let Some(((froid, chaud), (sec, humide))) = climat(e) else { return Ok(()) };
    let (t, h) = (p.temperature(), p.downfall());
    if t < froid {
        Err("Il fait trop froid ici : elle vit, mais ne fera pas de petits")
    } else if t > chaud {
        Err("Il fait trop chaud ici : elle s'ennuie, et ne fera pas de petits")
    } else if h < sec {
        Err("La terre est trop sèche ici : elle vit, mais ne fera pas de petits")
    } else if h > humide {
        Err("Il fait trop humide ici : elle vit, mais ne fera pas de petits")
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::betes::{fiche, toutes};
    use crate::usa::contrees as c;

    /// V14 : chacune se plait la ou elle vit ; le bison ne fait rien dans les dunes, l'orignal s'ennuie au desert.
    #[test]
    fn chaque_bete_a_son_climat() {
        for (e, p) in [(BISON, c::HERBES_HAUTES), (BISON, c::HERBES_COURTES), (ANTILOPE, c::HERBES_COURTES), (ORIGNAL, c::BOIS_DU_NORD), (ORIGNAL, c::SAPINS_NOIRS), (GRIZZLY, c::ALPINE), (ALLIGATOR, c::BAYOU), (ALLIGATOR, c::EVERGLADES), (CASTOR, c::BOIS_DU_NORD), (CROTALE, c::SONORA), (CROTALE, c::TEXAS), (CERF_DE_VIRGINIE, c::CORNOUILLERS), (MOUFLON, c::GRAND_CANYON), (OURS_NOIR, c::FUMANTES)] {
            assert!(s_y_plait(e, p).is_ok(), "{} en {} : {:?} ({}, {})", fiche(e).unwrap().mot, p.name(), s_y_plait(e, p), p.temperature(), p.downfall());
        }
        for (e, p) in [(BISON, c::VALLEE_BRULANTE), (ORIGNAL, c::SONORA), (ALLIGATOR, c::SOMMETS), (TATOU, c::MAINE)] {
            assert!(s_y_plait(e, p).is_err(), "{} en {}", fiche(e).unwrap().mot, p.name());
        }
        assert!(s_y_plait(BISON, Pays::Desert).is_err() && s_y_plait(VACHE, Pays::Desert).is_ok());
        for e in toutes().filter(|e| sauvage(*e)) {
            let k = de(e);
            assert_eq!(nageuse(e), k.allure.0 > 0.0);
            assert!(k.chasse.iter().all(|x| fiche(*x).is_some()));
        }
    }
}
