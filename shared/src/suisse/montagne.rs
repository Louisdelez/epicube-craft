//! Les outils de montagne de la Suisse (lot M8 de son plan) :
//! - le piolet s'accroche a la glace et a la neige dure (on y monte comme a une echelle), et taille des marches ;
//! - les crampons, chausses, ne glissent plus sur la glace ;
//! - la corde relie deux joueurs : si l'un tombe, l'autre le retient ; un piton plante dans la roche retient aussi ;
//! - le cor des Alpes s'entend a deux cents blocs, appelle le troupeau, et un autre cor lui repond.
//!
//! Le piolet ne prend que les parois, jamais un plafond : sous la glace, on ne reste pas pendu (rien ne bloque).
//! Le serveur fait la corde et le cor (`server::cordee`).
use crate::apport::*;
use crate::blocks::{self, B};
use crate::items::{self, Id, Slot, FEET, HEAD};
use crate::kori::{AOGORI, ASSHUKU};

/// La longueur de la corde : au-dela, elle se tend et retient.
pub const LONGUEUR_CORDE: f64 = 6.0;
/// Un piton plante retient a cette distance au plus.
pub const PITON_PORTEE: f64 = 8.0;
/// Le cor des Alpes s'entend a deux cents blocs.
pub const COR: f64 = 200.0;
/// Le troupeau qui l'entend vient jusqu'a ce pres du cor.
pub const COR_PRES: f64 = 5.0;
/// Un cor qui sonne dans ce temps apres un autre lui repond (en ticks : trente secondes).
pub const REPONSE: u64 = 600;
/// L'appel du troupeau dure une minute.
pub const APPEL: u64 = 1200;

/// Les crampons se portent aux pieds.
pub fn habit(id: Id) -> Option<(u8, f64)> {
    match id {
        CRAMPONS => Some((FEET, 1.0)),
        // Les lunettes de neige (M14) se portent sur la tete.
        LUNETTES_NEIGE => Some((HEAD, 1.0)),
        _ => None,
    }
}

pub fn raccommode(id: Id) -> Option<Id> {
    match id {
        CRAMPONS => Some(items::IRON_NUGGET),
        LUNETTES_NEIGE => Some(CRISTAL_ROCHE),
        _ => None,
    }
}

/// La glace : ordinaire, tassee, bleue.
pub fn glace(b: B) -> bool {
    matches!(b, blocks::ICE | ASSHUKU | AOGORI)
}

/// Ce a quoi le piolet mord : la glace et la neige dure.
pub fn prise(b: B) -> bool {
    glace(b) || b == blocks::SNOW_BLOCK
}

fn chausse(tenue: &[Slot]) -> bool {
    tenue.get(FEET as usize).copied().flatten().is_some_and(|s| s.id == CRAMPONS)
}

/// La glissance du sol sous les pieds : en crampons, la glace tient comme la pierre.
pub fn friction(b: B, tenue: &[Slot]) -> f32 {
    if glace(b) && chausse(tenue) {
        0.6
    } else {
        blocks::friction(b)
    }
}

/// Le piolet en main, une paroi de glace ou de neige dure contre soi (aux pieds ou a la tete, sur un cote) : on y
/// tient comme a une echelle. `pieds` : la position des pieds ; `bloc` lit le monde. Le dessus ne compte jamais.
pub fn accroche(tenu: Option<Id>, pieds: [f64; 3], bloc: impl Fn([i32; 3]) -> B) -> bool {
    if !matches!(tenu, Some(PIOLET | PIOLET_ARETE)) {
        return false;
    }
    let ici = [pieds[0].floor() as i32, pieds[2].floor() as i32];
    [0.1, 1.2].into_iter().any(|dy| {
        let y = (pieds[1] + dy).floor() as i32;
        [[0.45, 0.0], [-0.45, 0.0], [0.0, 0.45], [0.0, -0.45]].into_iter().any(|d| {
            let q = [(pieds[0] + d[0]).floor() as i32, y, (pieds[2] + d[1]).floor() as i32];
            [q[0], q[2]] != ici && prise(bloc(q))
        })
    })
}

/// La marche que le piolet taille dans un bloc de glace ou de neige dure : une demi-hauteur de neige tassee, ou l'on
/// pose le pied sans sauter.
pub fn marche(b: B) -> Option<(B, u8)> {
    prise(b).then_some((blocks::SNOW_LAYER, 3))
}

/// La direction d'ou vient un son, pour celui qui l'entend (le nord est vers -z).
pub fn direction(dx: f64, dz: f64) -> &'static str {
    let a = dz.atan2(dx).to_degrees().rem_euclid(360.0);
    ["à l'est", "au sud-est", "au sud", "au sud-ouest", "à l'ouest", "au nord-ouest", "au nord", "au nord-est"][((a + 22.5) / 45.0) as usize % 8]
}

/// Les recettes de la montagne.
pub fn recettes(v: &mut Vec<crate::craft::Recipe>) {
    use crate::craft::{add, ANY_LOG};
    use items::{IRON_INGOT as I, IRON_NUGGET as N, STICK as S, STRING as F};
    add(v, &["INI", " S ", " S "], &[('I', I), ('N', N), ('S', S)], PIOLET, 1);
    add(v, &["I I", "N N"], &[('I', I), ('N', N)], CRAMPONS, 1);
    add(v, &["FF", "FF", "FF"], &[('F', F)], CORDE, 1);
    add(v, &["I", "N"], &[('I', I), ('N', N)], PITON, 4);
    add(v, &["  L", " L ", "L  "], &[('L', ANY_LOG)], COR_DES_ALPES, 1);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::Stack;

    #[test]
    fn les_crampons_tiennent_sur_la_glace() {
        let mut tenue: [Slot; 4] = [None; 4];
        assert!(friction(blocks::ICE, &tenue) > 0.9);
        tenue[FEET as usize] = Some(Stack::new(CRAMPONS, 1));
        for b in [blocks::ICE, ASSHUKU, AOGORI] {
            assert_eq!(friction(b, &tenue), 0.6);
        }
        assert_eq!(friction(blocks::STONE, &tenue), blocks::friction(blocks::STONE));
        assert_eq!(crate::items::wear_slot(CRAMPONS), Some(FEET));
    }

    /// Le piolet tient contre une paroi de glace ou de neige dure ; sous un plafond de glace, il ne tient a rien :
    /// aucun blocage sous la glace.
    #[test]
    fn le_piolet_et_aucun_blocage_sous_la_glace() {
        let paroi = |q: [i32; 3]| if q[0] == 1 { blocks::ICE } else { blocks::AIR };
        let plafond = |q: [i32; 3]| if q[1] >= 2 { blocks::ICE } else { blocks::AIR };
        let neige = |q: [i32; 3]| if q[2] == -1 { blocks::SNOW_BLOCK } else { blocks::AIR };
        let pieds = [0.7, 0.0, 0.5];
        assert!(accroche(Some(PIOLET), pieds, paroi));
        assert!(accroche(Some(PIOLET), [0.5, 0.0, 0.2], neige));
        assert!(!accroche(None, pieds, paroi), "sans piolet");
        assert!(!accroche(Some(PIOLET), pieds, |q| if q[0] == 1 { blocks::STONE } else { blocks::AIR }), "la pierre n'est pas de la glace");
        // Collé au plafond, les pieds a 0,2 sous la glace : rien ne tient.
        for y in [0.0, 0.2, 0.75] {
            assert!(!accroche(Some(PIOLET), [0.5, y, 0.5], plafond), "pendu au plafond a {y}");
        }
        assert_eq!(marche(blocks::ICE), Some((blocks::SNOW_LAYER, 3)));
        assert_eq!(marche(blocks::STONE), None);
        assert_eq!((direction(0.0, -10.0), direction(10.0, 0.0), direction(-5.0, 5.0)), ("au nord", "à l'est", "au sud-ouest"));
    }
}
