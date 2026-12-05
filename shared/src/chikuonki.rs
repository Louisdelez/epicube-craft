//! Le chikuonki, le gramophone de l'ere Meiji, et ses rekōdo (JukeboxBlock, JukeboxBlockEntity, JukeboxSongPlayer,
//! JukeboxPlayable et les vingt-deux disques de Minecraft 26.3) :
//! - huit planches de toute essence autour d'un diamant ; 2 de durete, 6 de resistance, la hache va le plus vite ;
//! - un clic droit, une rekōdo en main, l'y pose (elle quitte la main, sauf en creatif) et le morceau commence ; un
//!   clic droit sur un chikuonki garni fait sauter la rekōdo par-dessus et coupe le morceau ;
//! - chaque rekōdo a sa duree (celle du disque de Minecraft qu'elle remplace) et sa force pour la balance onmyo, de 1
//!   a 15, tant qu'elle y est, jouee ou non ;
//! - tant qu'il joue, il donne un signal de 15 tout autour (faible) ; le fil s'y relie ; il se tait au bout du
//!   morceau, et la rekōdo reste dedans ;
//! - une tremie ou un lance-objets y met une rekōdo s'il est vide ; une tremie dessous la reprend (le signal du
//!   morceau la bloque tant qu'il joue) ;
//! - casse, il rend sa rekōdo ; on l'entend a 64 blocs ;
//! - les rekōdo : douze tombent d'un chōchin-obake tue par la fleche d'un samourai squelette (le squelette, le
//!   yuki-bushi, le doro-bushi, le kare-bushi) ; « Namida » de l'okubi tue par sa propre boule renvoyee ; « Yōgan-dori »
//!   du petit qui monte une poule, tue sur elle ; « Go » se fait de neuf eclats.
//!
//! Meta : bit 0, une rekōdo dedans ; bit 1, il joue. Art du bloc : les ticks qui restent au morceau.
use crate::blocks::B;
use crate::items::{Id, LATE_BASE};

/// Le chikuonki, apres le kakejiku.
pub const CHIKUONKI: B = crate::kakejiku::END;
/// Fin (exclue).
pub const END: B = CHIKUONKI + 1;

/// Meta : une rekōdo dedans ; il joue.
pub const HAS: u8 = 1;
pub const PLAYING: u8 = 2;

/// On l'entend a 64 blocs.
pub const RANGE: f64 = 64.0;

/// Une rekōdo : son titre, sa force pour la balance, sa duree en secondes.
pub struct Disc {
    pub title: &'static str,
    pub signal: u8,
    pub seconds: u16,
}

const fn d(title: &'static str, signal: u8, seconds: u16) -> Disc {
    Disc { title, signal, seconds }
}

/// Les vingt-deux rekōdo, dans l'ordre des disques de Minecraft 26.3 (13, cat, blocks, chirp, far, mall, mellohi,
/// stal, strad, ward, 11, wait, Pigstep, otherside, 5, Relic, Precipice, Creator, Creator (Music Box), Tears, Lava
/// Chicken, Bounce) : leurs forces et leurs durees ; des titres et des airs a nous.
pub const DISCS: [Disc; 22] = [
    d("Jūsan", 1, 178),
    d("Neko", 2, 185),
    d("Tsumiki", 3, 345),
    d("Saezuri", 4, 185),
    d("Haruka", 5, 174),
    d("Ichiba", 6, 197),
    d("Yūgure", 7, 96),
    d("Izakaya", 8, 150),
    d("Kokyū", 9, 188),
    d("Mamori", 10, 251),
    d("Jūichi", 11, 71),
    d("Matsu", 12, 237),
    d("Inoshishi-odori", 13, 148),
    d("Higan", 14, 195),
    d("Go", 15, 178),
    d("Ibutsu", 14, 219),
    d("Gake", 13, 299),
    d("Tsukurite", 12, 176),
    d("Tsukurite (orugōru)", 11, 73),
    d("Namida", 10, 175),
    d("Yōgan-dori", 9, 135),
    d("Hazumi", 8, 234),
];

/// La premiere rekōdo (objet) ; l'eclat de « Go ».
pub const FIRST: Id = LATE_BASE + 77;
pub const KAKERA: Id = LATE_BASE + 99;

/// Les rekōdo qui ont un role a part.
pub const GO: usize = 14;
pub const NAMIDA: usize = 19;
pub const YOGAN_DORI: usize = 20;
/// Celles que laisse un chōchin-obake tue par une fleche de samourai squelette : les douze premieres.
pub const STRUCK_BY_ARROW: usize = 12;

/// La rekōdo `k` (objet).
pub fn id(k: usize) -> Id {
    FIRST + k as Id
}

/// Le numero de la rekōdo de cet objet.
pub fn disc(id: Id) -> Option<usize> {
    (FIRST..FIRST + DISCS.len() as Id).contains(&id).then(|| (id - FIRST) as usize)
}

/// Le nom d'une rekōdo ou de l'eclat.
pub fn name(id: Id) -> Option<String> {
    if id == KAKERA {
        return Some("Éclat de rekōdo".to_string());
    }
    disc(id).map(|k| format!("Rekōdo « {} »", DISCS[k].title))
}

/// La duree du morceau, en ticks.
pub fn ticks(k: usize) -> u64 {
    DISCS[k].seconds as u64 * 20
}

/// Ce que lit la balance onmyo : la force de la rekōdo dedans, 0 sans elle.
pub fn comparator(disc_id: Option<Id>) -> u8 {
    disc_id.and_then(disc).map_or(0, |k| DISCS[k].signal)
}

/// Le signal qu'il donne : 15 tant qu'il joue.
pub fn signal(m: u8) -> u8 {
    if m & PLAYING != 0 {
        15
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D16g : les vingt-deux rekōdo, leurs forces et leurs durees ; les noms ; la recette ; le signal.
    #[test]
    fn the_discs_follow_minecraft() {
        assert_eq!(DISCS.len(), 22);
        assert_eq!(DISCS.iter().map(|d| d.signal).collect::<Vec<_>>(), [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 14, 13, 12, 11, 10, 9, 8]);
        assert_eq!((DISCS[2].seconds, DISCS[10].seconds, DISCS[16].seconds), (345, 71, 299));
        assert_eq!(disc(id(21)), Some(21));
        assert_eq!(disc(KAKERA), None);
        assert_eq!(id(21) + 1, KAKERA);
        assert_eq!(KAKERA + 1, crate::items::LATE_END);
        assert_eq!(crate::items::name(id(1)), "Rekōdo « Neko »");
        assert_eq!(crate::items::name(KAKERA), "Éclat de rekōdo");
        assert_eq!(crate::items::max_stack(id(3)), 1);
        assert_eq!(crate::items::max_stack(KAKERA), 64);
        assert_eq!(comparator(Some(id(GO))), 15);
        assert_eq!(comparator(None), 0);
        assert_eq!((signal(HAS), signal(HAS | PLAYING)), (0, 15));
        use crate::items::{self as it, Stack};
        let grid = |cells: [Id; 9]| cells.map(|id| (id != 0).then(|| Stack::new(id, 1))).to_vec();
        let p = crate::blocks::PLANKS as Id;
        assert_eq!(crate::craft::result(&grid([p, p, p, p, it::DIAMOND, p, p, p, p])).map(|s| s.id), Some(CHIKUONKI as Id));
        assert_eq!(crate::craft::result(&grid([KAKERA; 9])).map(|s| s.id), Some(id(GO)));
        assert_eq!(it::name(CHIKUONKI as Id), "Chikuonki");
    }
}
