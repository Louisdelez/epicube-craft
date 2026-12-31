//! La jarre haniwa, la poterie ornee (DecoratedPotBlock, DecoratedPotBlockEntity, DecoratedPotRecipe et
//! PotDecorations de Minecraft 26.3) :
//! - quatre tuiles kawara ou tessons en croix sur l'etabli (dessus, gauche, droite, dessous) : le tesson du haut
//!   orne son dos, celui de gauche son flanc gauche, celui de droite son flanc droit, celui du bas sa face ; une
//!   tuile laisse le flanc nu ;
//! - posee, elle tourne sa face vers qui la pose ; elle se casse d'un coup, sans outil ;
//! - elle garde une pile d'un seul objet : un clic droit en y met un de l'objet tenu, si elle est vide ou en a deja
//!   de pareils sans etre pleine (elle tressaille de contentement) ; sinon, ou la main vide, elle tressaille de
//!   refus ; une tremie la remplit et la vide, la balance lit sa pile ;
//! - cassee avec un outil ou une arme qui brise (katana, hache, pioche, pelle, houe, yari, tetsubo...) sans Toucher
//!   de soie, ou touchee par une fleche, elle eclate en ses quatre tuiles et tessons ; autrement, elle tombe entiere
//!   avec ses ornements ; son contenu tombe toujours.
//!
//! Meta : bits 0 et 1, le sens de sa face (`DIRS4`). Art du bloc et de l'objet : ses ornements, cinq bits par flanc
//! (dos, gauche, droite, face) : 0 une tuile, k + 1 le tesson `k`.
use crate::blocks::{t, Piece, B};
use crate::items::{self as it, Id, Slot, Stack};

/// La jarre, apres le gravier a fouiller.
pub const HANIWA: B = crate::hakkutsu::END;
/// Fin (exclue).
pub const END: B = HANIWA + 1;

/// Les flancs, dans l'ordre de leurs ornements.
pub const BACK: usize = 0;
pub const LEFT: usize = 1;
pub const RIGHT: usize = 2;
pub const FRONT: usize = 3;

/// Ses ornements : le tesson de chaque flanc (None, une tuile).
pub fn sides(art: u64) -> [Option<usize>; 4] {
    std::array::from_fn(|k| match (art >> (5 * k)) & 31 {
        0 => None,
        n => Some(n as usize - 1).filter(|n| *n < crate::hakkutsu::MOTIFS.len()),
    })
}

/// L'art de ces ornements.
pub fn pack(sides: [Option<usize>; 4]) -> u64 {
    sides.iter().enumerate().fold(0, |a, (k, s)| a | (s.map_or(0, |n| n as u64 + 1) << (5 * k)))
}

/// Ce que vaut une case de la recette : une tuile (None) ou un tesson.
fn part(id: Id) -> Option<Option<usize>> {
    if id == it::KAWARA_HEN {
        Some(None)
    } else {
        crate::hakkutsu::motif(id).map(Some)
    }
}

/// La recette (DecoratedPotRecipe) : sur l'etabli, une tuile ou un tesson en haut, a gauche, a droite et en bas,
/// rien ailleurs.
pub fn craft(grid: &[Slot]) -> Option<Stack> {
    if grid.len() != 9 {
        return None;
    }
    let cross = [1, 3, 5, 7];
    if (0..9).any(|i| !cross.contains(&i) && grid[i].is_some()) {
        return None;
    }
    let mut got = [None; 4];
    // Dos : en haut ; gauche, droite ; face : en bas.
    for (k, i) in cross.iter().enumerate() {
        got[k] = part(grid[*i]?.id)?;
    }
    Some(Stack { art: pack(got), ..Stack::new(HANIWA as Id, 1) })
}

/// Ce qui la brise (l'etiquette `breaks_decorated_pots`) : les outils et le katana, le yari, le tetsubo, le tanto,
/// la naginata.
pub fn breaks(tool: Option<Id>) -> bool {
    tool.is_some_and(|id| it::tool(id).is_some() || matches!(id, it::YARI | it::TETSUBO | it::TANTO | it::NAGINATA))
}

/// Ses quatre tuiles et tessons, quand elle eclate.
pub fn shards(art: u64) -> Vec<Stack> {
    sides(art).iter().map(|s| Stack::new(s.map_or(it::KAWARA_HEN, crate::hakkutsu::tesson), 1)).collect()
}

/// Ce qu'elle laisse, cassee par cet outil (sans son contenu) : ses morceaux, ou elle-meme avec ses ornements.
pub fn drops(art: u64, tool: Option<Id>, silk: bool) -> Vec<Stack> {
    if breaks(tool) && !silk {
        shards(art)
    } else {
        vec![Stack { art, ..Stack::new(HANIWA as Id, 1) }]
    }
}

/// Peut-on y mettre un de `held`, elle qui garde `inside` (DecoratedPotBlock.useItemOn) ?
pub fn accepts(inside: Option<Stack>, held: Stack) -> bool {
    match inside {
        None => crate::rangement::tient(&crate::rangement::JARRE, &[Some(Stack { n: 1, ..held })]),
        Some(s) => it::same(&s, &held) && s.n < it::max_stack(s.id) && crate::rangement::tient(&crate::rangement::JARRE, &[Some(Stack { n: s.n + 1, ..s })]),
    }
}

/// Le sens de sa face.
pub fn face(m: u8) -> [i32; 3] {
    crate::signal::DIRS4[(m & 3) as usize]
}

/// Le sens d'un flanc, pour une jarre tournee ainsi : son dos, sa gauche et sa droite (vues de face), sa face.
pub fn side_dir(m: u8, side: usize) -> [i32; 3] {
    let f = face(m);
    // A droite de qui regarde la face (face au sud : l'est).
    let right = [f[2], 0, -f[0]];
    match side {
        BACK => [-f[0], 0, -f[2]],
        LEFT => [-right[0], 0, -right[2]],
        RIGHT => right,
        _ => f,
    }
}

/// Le corps, le col et la levre, en seiziemes : la jarre fait toute la hauteur d'un bloc.
pub const BODY: [f32; 6] = [1.0, 0.0, 1.0, 15.0, 12.0, 15.0];
pub const NECK: [f32; 6] = [4.0, 12.0, 4.0, 12.0, 14.0, 12.0];
pub const LIP: [f32; 6] = [3.0, 14.0, 3.0, 13.0, 16.0, 13.0];
/// Ce qui arrete et ce qu'on vise.
pub const HULL: [f32; 6] = [1.0, 0.0, 1.0, 15.0, 16.0, 15.0];

/// Les pieces de la jarre (nue ; les tessons se dessinent par-dessus, voir le client).
pub fn parts() -> Vec<Piece> {
    let s = |v: [f32; 6]| v.map(|k| k / 16.0);
    let (side, top, bottom) = (t::HANIWA, t::HANIWA + 1, t::HANIWA + 2);
    vec![
        (s(BODY), [side, side, top, bottom, side, side], false),
        (s(NECK), [side, side, top, bottom, side, side], false),
        (s(LIP), [side, side, top, bottom, side, side], false),
    ]
}

/// Le signal que la balance lit : rien vide, sinon 1 a 15 selon sa pile.
pub fn comparator(inside: Option<Stack>) -> u8 {
    inside.map_or(0, |s| (s.n as f32 / it::max_stack(s.id) as f32 * 14.0) as u8 + 1)
}

/// Le tressaillement : de contentement (sept ticks), de refus (dix).
pub const WOBBLE_YES: f32 = 7.0;
pub const WOBBLE_NO: f32 = 10.0;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hakkutsu::{tesson, HEART, SKULL};

    /// D16j : la recette en croix, les ornements, ce qu'elle laisse selon l'outil, ce qu'elle accepte.
    #[test]
    fn the_haniwa_wears_its_sherds() {
        let k = it::KAWARA_HEN;
        let grid = |cells: [Id; 9]| cells.map(|id| (id != 0).then(|| Stack::new(id, 1))).to_vec();
        // Quatre tuiles : la jarre nue ; un coeur en bas, un crane en haut : sa face et son dos.
        let plain = craft(&grid([0, k, 0, k, 0, k, 0, k, 0])).unwrap();
        assert_eq!((plain.id, plain.art), (HANIWA as Id, 0));
        let pot = craft(&grid([0, tesson(SKULL), 0, k, 0, k, 0, tesson(HEART), 0])).unwrap();
        assert_eq!(sides(pot.art), [Some(SKULL), None, None, Some(HEART)]);
        assert_eq!(pack(sides(pot.art)), pot.art);
        assert_eq!(it::max_stack(HANIWA as Id), 1);
        assert_eq!(it::name(HANIWA as Id), "Jarre haniwa");
        // La pioche la brise en ses morceaux ; la main ou le Toucher de soie la rendent entiere.
        let pick = it::tool_id(it::PICK, 0);
        assert_eq!(drops(pot.art, Some(pick), false).iter().map(|s| s.id).collect::<Vec<_>>(), [tesson(SKULL), k, k, tesson(HEART)]);
        assert_eq!(drops(pot.art, None, false), vec![pot]);
        assert_eq!(drops(pot.art, Some(pick), true), vec![pot]);
        assert!(breaks(Some(it::YARI)) && !breaks(Some(it::STICK)));
        // Une pile d'un seul objet, pareil a lui-meme, jusqu'a sa taille.
        // (Ce qui passe par le col et tient dans la jarre : ni un bloc d'un metre, ni cent kilos de charbon.)
        assert!(accepts(None, Stack::new(it::APPLE, 1)) && !accepts(None, Stack::new(crate::blocks::STONE as Id, 1)) && !accepts(None, Stack::new(it::COAL, 1)));
        assert!(accepts(Some(Stack::new(it::APPLE, 5)), Stack::new(it::APPLE, 1)));
        assert!(!accepts(Some(Stack::new(it::DIAMOND, 64)), Stack::new(it::DIAMOND, 1)));
        assert!(!accepts(Some(Stack::new(it::APPLE, 5)), Stack::new(it::DIAMOND, 1)));
        assert_eq!((comparator(None), comparator(Some(Stack::new(it::COAL, 1))), comparator(Some(Stack::new(it::COAL, 64)))), (0, 1, 15));
        // Ses flancs tournent avec elle ; gauche et droite se font face.
        for m in 0..4 {
            let (l, r) = (side_dir(m, LEFT), side_dir(m, RIGHT));
            assert_eq!([l[0] + r[0], l[2] + r[2]], [0, 0]);
            assert_eq!(side_dir(m, FRONT), face(m));
        }
        // La face au sud (+z) : sa droite, pour qui la regarde depuis le sud, est a l'est (+x).
        let south = crate::signal::DIRS4.iter().position(|d| *d == [0, 0, 1]).unwrap() as u8;
        assert_eq!(side_dir(south, RIGHT), [1, 0, 0]);
    }
}
