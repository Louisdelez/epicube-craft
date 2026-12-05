//! Le kumiki, le bloc de jonction des modeles (JigsawBlock, JigsawBlockEntity et JigsawPlacement de Minecraft 26.3) :
//! - un bloc du createur : pose et ouvert en creatif seulement ; il ne se casse pas hors du creatif (durete -1,
//!   resistance 3 600 000) ; il ne laisse rien ;
//! - il regarde vers la face cliquee ; pose sur un dessus ou un dessous, son « haut » se tourne vers le joueur
//!   (FrontAndTop : douze orientations) ;
//! - il porte un nom, une cible (le nom du kumiki ou s'accrocher), une reserve (les modeles dont on tire la piece
//!   suivante : ici, les modeles gardes sous « reserve/... »), le bloc qui le remplace une fois la piece posee, sa
//!   jointure (roulante ou alignee, pour un kumiki tourne vers le haut ou le bas), ses priorites de pose et de choix ;
//! - deux kumiki s'accrochent face a face, la cible de l'un etant le nom de l'autre ; tournes vers le haut ou le bas,
//!   ils doivent avoir le meme « haut », sauf jointure roulante ;
//! - « Generer » tire une piece de sa reserve, tournee au hasard, dont le kumiki nomme comme sa cible se pose devant
//!   lui ; puis, niveau apres niveau, chaque kumiki des pieces posees en accroche une autre (les plus prioritaires
//!   d'abord), sans qu'aucune piece n'en chevauche une autre, a 128 blocs au plus ; enfin chaque kumiki pose devient
//!   son bloc de remplacement, sauf si l'on garde les kumiki.
use crate::blocks::B;
use crate::signal::{DIRS4, DIRS6};

/// Le kumiki, apres le kuhaku.
pub const KUMIKI: B = crate::hinagata::END;
/// Fin (exclue).
pub const END: B = KUMIKI + 1;

/// Les niveaux de generation (0 a 20), la portee des pieces.
pub const MAX_LEVELS: u8 = 20;
pub const MAX_DISTANCE: i32 = 128;
/// La reserve vide (minecraft:empty) : rien ne s'accroche.
pub const EMPTY: &str = "empty";

/// Le devant (indice de `DIRS6`, bits 0 a 2) et le haut (indice de `DIRS4`, bits 3 et 4 ; vers le haut pour un
/// kumiki tourne de cote).
pub fn front(m: u8) -> u8 {
    (m & 7).min(5)
}

pub fn top(m: u8) -> u8 {
    (m >> 3) & 3
}

pub fn meta(front: u8, top: u8) -> u8 {
    front.min(5) | (top & 3) << 3
}

/// Tourne-t-il vers le haut ou le bas ?
pub fn vertical(m: u8) -> bool {
    matches!(front(m), 2 | 3)
}

/// L'orientation d'un kumiki pose (JigsawBlock.getStateForPlacement) : vers la face cliquee ; sur un dessus ou un
/// dessous, son haut vers le joueur (a l'oppose de son regard).
pub fn placed(normal: [i32; 3], look: [f64; 3]) -> u8 {
    let f = DIRS6.iter().position(|d| *d == normal).unwrap_or(2) as u8;
    let toward = crate::signal::index4([-look[0], 0.0, -look[2]]);
    meta(f, if matches!(f, 2 | 3) { toward } else { 0 })
}

/// La meta tournee avec un modele.
pub fn turn(m: u8, mirror: u8, rotation: u8) -> u8 {
    let f = crate::hinagata::turn6(front(m), mirror, rotation);
    let t = if vertical(m) { crate::hinagata::turn4(top(m), mirror, rotation) } else { top(m) };
    meta(f, t)
}

/// Ce qu'un kumiki porte (les champs de JigsawBlockEntity), ecrit en texte sur sa case.
#[derive(Clone, Debug, PartialEq)]
pub struct Joint {
    pub name: String,
    pub target: String,
    pub pool: String,
    /// Le bloc qui le remplace (un mot de commande, comme pour /poser ; vide : l'air).
    pub final_state: String,
    /// Jointure roulante (sinon alignee) ; ne compte que tourne vers le haut ou le bas.
    pub rollable: bool,
    pub place_priority: i32,
    pub select_priority: i32,
}

impl Default for Joint {
    fn default() -> Joint {
        Joint { name: String::new(), target: String::new(), pool: EMPTY.to_string(), final_state: "air".to_string(), rollable: true, place_priority: 0, select_priority: 0 }
    }
}

impl Joint {
    pub fn encode(&self) -> String {
        let clean = |s: &str| s.replace(['\n', '\r'], " ");
        format!(
            "nom={}\ncible={}\nreserve={}\nfinal={}\nroulante={}\npose={}\nchoix={}",
            clean(&self.name),
            clean(&self.target),
            clean(&self.pool),
            clean(&self.final_state),
            self.rollable as u8,
            self.place_priority,
            self.select_priority
        )
    }

    pub fn decode(text: &str) -> Joint {
        let mut j = Joint::default();
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            match k {
                "nom" => j.name = v.to_string(),
                "cible" => j.target = v.to_string(),
                "reserve" => j.pool = v.to_string(),
                "final" => j.final_state = v.to_string(),
                "roulante" => j.rollable = v == "1",
                "pose" => j.place_priority = v.parse().unwrap_or(0),
                "choix" => j.select_priority = v.parse().unwrap_or(0),
                _ => {}
            }
        }
        for s in [&mut j.name, &mut j.target, &mut j.pool, &mut j.final_state] {
            s.truncate(crate::hinagata::MAX_NAME);
        }
        j
    }

    /// Le bloc de remplacement (l'air s'il ne se lit pas).
    pub fn final_block(&self) -> B {
        let w = self.final_state.trim();
        if w.is_empty() || w == "air" || w == "minecraft:air" {
            return crate::blocks::AIR;
        }
        crate::commands::item_from(w).and_then(crate::items::place_block).unwrap_or(crate::blocks::AIR)
    }
}

/// Deux kumiki s'accrochent-ils (JigsawBlock.canAttach) ? `a` (meta, jointure) cherche `b` (meta) : face a face, et,
/// tournes vers le haut ou le bas, avec le meme haut sauf jointure roulante. (Les noms se comparent a part.)
pub fn can_attach(a: u8, a_rollable: bool, b: u8) -> bool {
    let (fa, fb) = (DIRS6[front(a) as usize], DIRS6[front(b) as usize]);
    let facing = fa == [-fb[0], -fb[1], -fb[2]];
    facing && (!vertical(a) || a_rollable || top(a) == top(b))
}

/// La case ou se pose ce qui s'accroche a un kumiki : devant lui.
pub fn ahead(p: [i32; 3], m: u8) -> [i32; 3] {
    let d = DIRS6[front(m) as usize];
    [p[0] + d[0], p[1] + d[1], p[2] + d[2]]
}

/// Les noms de modeles d'une reserve : ceux qui commencent par « reserve/ » (dans le meme espace de noms).
pub fn in_pool(pool: &str, model: &str) -> bool {
    let p = crate::hinagata::full_name(pool.trim_end_matches('/'));
    let m = crate::hinagata::full_name(model);
    pool.trim() != EMPTY && m.len() > p.len() + 1 && m.starts_with(&p) && m.as_bytes()[p.len()] == b'/'
}

/// Deux boites (coin bas, coin haut exclu) se chevauchent-elles ?
pub fn overlap(a: ([i32; 3], [i32; 3]), b: ([i32; 3], [i32; 3])) -> bool {
    (0..3).all(|k| a.0[k] < b.1[k] && b.0[k] < a.1[k])
}

/// Le sens du haut, pour le dessin.
pub fn top_dir(m: u8) -> [i32; 3] {
    if vertical(m) {
        DIRS4[top(m) as usize]
    } else {
        [0, 1, 0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks;
    use crate::items as it;

    /// D17d : le bloc du createur, l'orientation posee, les donnees, l'accroche, la reserve, la rotation.
    #[test]
    fn the_kumiki_joins_face_to_face() {
        assert!(it::break_time(KUMIKI, None).is_none());
        let mut rng = crate::util::Rng::new(1);
        assert!(it::drops(KUMIKI, 0, &mut rng).is_empty());
        assert_eq!(it::name(KUMIKI as it::Id), "Kumiki");
        assert!(blocks::solid(KUMIKI, 0));
        assert_eq!(crate::signal::push_kind(KUMIKI, 0), crate::signal::Push::Fixed);
        // Pose sur un flanc : vers lui, le haut en haut ; sur un dessus : le haut vers le joueur.
        assert_eq!(placed([1, 0, 0], [-1.0, 0.0, 0.0]), meta(0, 0));
        assert_eq!(placed([0, 1, 0], [0.0, -0.5, 1.0]), meta(2, 3));
        // Les donnees.
        let j = Joint { name: "porte".into(), target: "seuil".into(), pool: "village/rues".into(), final_state: "planches".into(), rollable: false, place_priority: 3, select_priority: -2 };
        assert_eq!(Joint::decode(&j.encode()), j);
        assert_eq!(Joint::default().final_block(), blocks::AIR);
        assert_eq!(Joint { final_state: crate::commands::item_word(blocks::STONE as it::Id), ..Default::default() }.final_block(), blocks::STONE);
        // Face a face ; de cote, le haut ne compte pas ; vers le haut, il compte, sauf jointure roulante.
        assert!(can_attach(meta(0, 0), false, meta(1, 0)) && !can_attach(meta(0, 0), false, meta(4, 0)));
        assert!(can_attach(meta(2, 1), true, meta(3, 2)) && !can_attach(meta(2, 1), false, meta(3, 2)) && can_attach(meta(2, 1), false, meta(3, 1)));
        assert_eq!(ahead([0, 0, 0], meta(5, 0)), [0, 0, -1]);
        // La reserve.
        assert!(in_pool("village/rues", "village/rues/croisee") && in_pool("epicube:village/rues", "village/rues/a") && !in_pool("village/rues", "village/ruesx/a") && !in_pool("empty", "empty/a"));
        assert!(overlap(([0, 0, 0], [2, 2, 2]), ([1, 1, 1], [3, 3, 3])) && !overlap(([0, 0, 0], [2, 2, 2]), ([2, 0, 0], [3, 2, 2])));
        // Tourne d'un quart : +x vers +z ; tourne vers le haut, son haut tourne aussi.
        assert_eq!(turn(meta(0, 0), 0, 1), meta(4, 0));
        assert_eq!(turn(meta(2, 0), 0, 1), meta(2, 2));
        assert_eq!(crate::hinagata::turn_meta(KUMIKI, meta(0, 0), 0, 1), meta(4, 0));
    }
}
