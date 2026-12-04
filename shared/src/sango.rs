//! Les coraux sango (D15a : CoralBlock, CoralPlantBlock, CoralFanBlock, CoralWallFanBlock et leurs formes mortes de
//! Minecraft 26.3). Cinq coraux : le kuda-sango bleu (tube), le momo-sango rose (cerveau), l'awa-sango violet
//! (bulles), l'hi-sango rouge (feu), le tsuno-sango jaune (corne) ; chacun en bloc, en corail, en eventail (pose au
//! sol ou au mur), vivant ou blanchi.
//! - Un corail vivant qui ne touche pas l'eau (dans l'eau, ou une de ses six faces contre de l'eau) blanchit trois a
//!   cinq secondes plus tard.
//! - Le bloc se casse a la pioche : vivant, il rend le bloc blanchi (lui-meme au Toucher de soie). Le corail et
//!   l'eventail ne se recoltent qu'au Toucher de soie.
//! - Le corail et l'eventail tiennent sur un dessus plein (au mur, sur un flanc plein) ; sans appui, ils
//!   disparaissent sans rien laisser.
//!
//! Dans l'eau, le corail et l'eventail sont une source d'eau qui les porte (comme le kombu) : meta `W` et plus, voir
//! `of` et `place`. Hors de l'eau, ce sont leurs blocs, l'eventail portant sa face (0 au sol, 1 + direction au mur).
use crate::blocks::{B, WATER};

/// Les couleurs : bleu, rose, violet, rouge, jaune.
pub const COLORS: u8 = 5;
pub const NAMES: [&str; 5] = ["Kuda-sango", "Momo-sango", "Awa-sango", "Hi-sango", "Tsuno-sango"];
/// Leur teinte, vivants (pour les cartes, les particules).
pub const RGB: [u32; 5] = [0x3060D8, 0xD860A0, 0xA040B8, 0xC83030, 0xE0C040];

/// Les blocs, apres l'ezu-dai : vivants (cinq), blanchis (cinq) ; puis les coraux, puis les eventails, de meme.
pub const START: B = crate::ezu::END;
pub const END: B = START + 30;

/// La meta d'une source d'eau qui porte un corail ou un eventail : `W` + code (voir `of`).
pub const W: u8 = 64;
const W_END: u8 = W + 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    Block,
    Plant,
    Fan,
}

/// Un corail : sa forme, sa couleur, blanchi ou non, au mur (la direction de `signal::DIRS4` vers laquelle il
/// pointe, loin du mur), dans l'eau.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Coral {
    pub form: Form,
    pub color: u8,
    pub dead: bool,
    pub wall: Option<u8>,
    pub wet: bool,
}

/// Le bloc (et l'objet) d'un corail de cette forme, de cette couleur.
pub fn block(form: Form, color: u8, dead: bool) -> B {
    let k = match form {
        Form::Block => 0,
        Form::Plant => 10,
        Form::Fan => 20,
    };
    START + k + dead as B * 5 + (color % COLORS) as B
}

/// Est-ce un bloc de corail (sous l'une de ses formes, hors de l'eau) ?
pub fn is(b: B) -> bool {
    (START..END).contains(&b)
}

/// Cette eau porte-t-elle un corail ?
pub fn is_wet(b: B, m: u8) -> bool {
    b == WATER && (W..W_END).contains(&m)
}

/// Le corail d'une case : un bloc de corail, ou l'eau qui en porte un.
pub fn of(b: B, m: u8) -> Option<Coral> {
    if is_wet(b, m) {
        let k = m - W;
        return Some(if k < 20 {
            let (form, rest) = if k < 10 { (Form::Plant, k) } else { (Form::Fan, k - 10) };
            Coral { form, color: rest % 5, dead: rest >= 5, wall: None, wet: true }
        } else {
            let r = (k - 20) / 4;
            Coral { form: Form::Fan, color: r % 5, dead: r >= 5, wall: Some((k - 20) % 4), wet: true }
        });
    }
    if !is(b) {
        return None;
    }
    let k = (b - START) as u8;
    let form = match k / 10 {
        0 => Form::Block,
        1 => Form::Plant,
        _ => Form::Fan,
    };
    let wall = (form == Form::Fan && (1..=4).contains(&m)).then(|| m - 1);
    Some(Coral { form, color: k % 5, dead: k % 10 >= 5, wall, wet: false })
}

/// La case d'un corail : (bloc, meta).
pub fn place(c: Coral) -> (B, u8) {
    let r = c.dead as u8 * 5 + c.color % COLORS;
    match (c.form, c.wet, c.wall) {
        (Form::Plant, true, _) => (WATER, W + r),
        (Form::Fan, true, None) => (WATER, W + 10 + r),
        (Form::Fan, true, Some(d)) => (WATER, W + 20 + r * 4 + (d & 3)),
        (Form::Fan, false, Some(d)) => (block(c.form, c.color, c.dead), 1 + (d & 3)),
        _ => (block(c.form, c.color, c.dead), 0),
    }
}

/// Le meme corail, blanchi.
pub fn bleached(c: Coral) -> Coral {
    Coral { dead: true, ..c }
}

/// Le bloc qui porte le corail : dessous, ou le mur derriere l'eventail.
pub fn support(c: Coral, p: [i32; 3]) -> Option<[i32; 3]> {
    match (c.form, c.wall) {
        (Form::Block, _) => None,
        (_, Some(d)) => {
            let v = crate::signal::DIRS4[d as usize & 3];
            Some([p[0] - v[0], p[1], p[2] - v[2]])
        }
        _ => Some([p[0], p[1] - 1, p[2]]),
    }
}

/// Le corail touche-t-il l'eau (scanForWater) ? Le bloc par l'une de ses six faces ; le corail et l'eventail aussi
/// s'ils sont eux-memes dans l'eau. `get` donne le bloc des cases voisines.
pub fn touches_water(c: Coral, p: [i32; 3], get: impl Fn([i32; 3]) -> B) -> bool {
    (c.wet && c.form != Form::Block) || crate::signal::DIRS6.iter().any(|d| get(crate::signal::add(p, *d)) == WATER)
}

/// Ce que rend un corail casse : le bloc vivant, le bloc blanchi a la pioche (lui-meme au Toucher de soie) ; le
/// bloc blanchi, lui-meme a la pioche ; le corail et l'eventail, eux-memes au Toucher de soie seulement.
pub fn drops(c: Coral, pick: bool, silk: bool) -> Option<B> {
    match c.form {
        Form::Block if silk && pick => Some(block(Form::Block, c.color, c.dead)),
        Form::Block if pick => Some(block(Form::Block, c.color, true)),
        Form::Block => None,
        _ => silk.then(|| block(c.form, c.color, c.dead)),
    }
}

/// Le nom d'un bloc de corail.
pub fn name(b: B) -> Option<String> {
    let c = of(b, 0)?;
    let base = NAMES[c.color as usize];
    let dead = if c.dead { " blanchi" } else { "" };
    Some(match c.form {
        Form::Block => format!("Bloc de {}{dead}", base.to_lowercase()),
        Form::Plant => format!("{base}{dead}"),
        Form::Fan => format!("Éventail de {}{dead}", base.to_lowercase()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D15a : les trente blocs, l'eau qui porte les coraux, l'appui, l'eau qui les garde en vie, ce qu'ils rendent.
    #[test]
    fn the_sango_live_in_the_water() {
        // Chaque forme se relit telle qu'on l'a posee, dans l'eau comme hors de l'eau.
        for form in [Form::Block, Form::Plant, Form::Fan] {
            for color in 0..COLORS {
                for dead in [false, true] {
                    let walls: Vec<Option<u8>> = if form == Form::Fan { vec![None, Some(0), Some(1), Some(2), Some(3)] } else { vec![None] };
                    for wall in walls {
                        for wet in [false, true] {
                            if wet && form == Form::Block {
                                continue;
                            }
                            let c = Coral { form, color, dead, wall, wet };
                            let (b, m) = place(c);
                            assert_eq!(of(b, m), Some(c), "{c:?}");
                            assert_eq!(is_wet(b, m), wet);
                        }
                    }
                }
            }
        }
        assert_eq!(END - START, 30);
        assert_eq!(of(WATER, 0), None);
        assert_eq!(of(WATER, crate::blocks::KELP), None);
        // L'appui : dessous, ou le mur derriere l'eventail tourne vers +x.
        let fan = Coral { form: Form::Fan, color: 0, dead: false, wall: Some(0), wet: true };
        assert_eq!(support(fan, [5, 5, 5]), Some([4, 5, 5]));
        assert_eq!(support(Coral { wall: None, ..fan }, [5, 5, 5]), Some([5, 4, 5]));
        // L'eau : dans l'eau, il vit ; un bloc a sec, seulement s'il touche l'eau.
        let dry = |_: [i32; 3]| crate::blocks::AIR;
        assert!(touches_water(fan, [0, 0, 0], dry));
        let blk = Coral { form: Form::Block, color: 2, dead: false, wall: None, wet: false };
        assert!(!touches_water(blk, [0, 0, 0], dry));
        assert!(touches_water(blk, [0, 0, 0], |q| if q == [0, 1, 0] { WATER } else { crate::blocks::AIR }));
        // Ce qu'ils rendent.
        assert_eq!(drops(blk, true, false), Some(block(Form::Block, 2, true)));
        assert_eq!(drops(blk, true, true), Some(block(Form::Block, 2, false)));
        assert_eq!(drops(blk, false, false), None);
        assert_eq!(drops(fan, true, false), None);
        assert_eq!(drops(fan, false, true), Some(block(Form::Fan, 0, false)));
        assert_eq!(name(block(Form::Fan, 4, true)).as_deref(), Some("Éventail de tsuno-sango blanchi"));
        assert_eq!(name(block(Form::Block, 0, false)).as_deref(), Some("Bloc de kuda-sango"));
    }
}
