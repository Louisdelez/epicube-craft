//! Les garnitures maki-e : les dix-huit gabarits de forge qui laquent un motif sur une armure (les garnitures
//! d'armure de Minecraft 26.3 : ArmorTrim, TrimPatterns, TrimMaterials, SmithingTrimRecipe et la recopie des gabarits) :
//! - a la kajiba, un gabarit, une piece d'armure et une matiere laquent le motif du gabarit, dans la couleur de la
//!   matiere, sur la piece ; le gabarit et la matiere s'en vont ; la piece garde ses enchantements et son usure ; une
//!   piece qui porte deja ce motif, de cette matiere, ne se forge pas ;
//! - onze matieres : le cristal de braise, le fer, le tamahagane, la poudre de foudre, l'akagane, l'or, le koban, le
//!   diamant, le gunjo, le suisho et la brique d'urushi ; sur une armure de la meme matiere, la laque est plus sombre ;
//! - toutes les pieces d'armure se garnissent (la carapace de kappa aussi), pas la robe de plumes ;
//! - un gabarit se recopie a l'etabli : sept diamants autour de lui, son bloc dessous, deux gabarits ;
//! - on les trouve dans les coffres : Me no Sora (fleche), Yomi (cotes), le bastion (groin), la tombe (dune), le
//!   temple (foret), les ruines des pistes (guide, eleveur, faconneur, hote) ; l'o-shachihoko tue laisse la maree une
//!   fois sur cinq.
//!
//! La parure d'une piece d'armure : le motif + 1 dans l'octet bas (0 : aucune), la matiere dans l'octet suivant.
use crate::items::{self as it, Id, Stack, LATE_BASE};

/// Les gabarits, apres le yoroi-kake.
pub const FIRST: Id = LATE_BASE + 125;
pub const PATTERNS: usize = 18;
/// Fin (exclue).
pub const END: Id = FIRST + PATTERNS as Id;

/// Les motifs : (nom, ce qu'ils figurent).
pub const NAMES: [&str; PATTERNS] = [
    "Bannin", "Sakyū", "Kaigan", "Mori", "Mamori", "Me", "Akuryō", "Shio", "Hana", "Abara", "Tō", "Michishirube", "Takumi", "Shijima", "Sodate", "Aruji", "Nagare", "Inazuma",
];
/// Les motifs, dans l'ordre de Minecraft : sentinelle, dune, cote, sauvage, gardien, oeil, vex, maree, groin, cote
/// (rib), fleche, guide, faconneur, silence, eleveur, hote, flux, eclair.
pub const SENTRY: usize = 0;
pub const DUNE: usize = 1;
pub const COAST: usize = 2;
pub const WILD: usize = 3;
pub const WARD: usize = 4;
pub const EYE: usize = 5;
pub const VEX: usize = 6;
pub const TIDE: usize = 7;
pub const SNOUT: usize = 8;
pub const RIB: usize = 9;
pub const SPIRE: usize = 10;
pub const WAYFINDER: usize = 11;
pub const SHAPER: usize = 12;
pub const SILENCE: usize = 13;
pub const RAISER: usize = 14;
pub const HOST: usize = 15;
pub const FLOW: usize = 16;
pub const BOLT: usize = 17;

/// Le gabarit d'un motif.
pub const fn template(k: usize) -> Id {
    FIRST + k as Id
}

/// Le motif d'un gabarit.
pub fn pattern_of(id: Id) -> Option<usize> {
    (FIRST..END).contains(&id).then(|| (id - FIRST) as usize)
}

/// Le bloc qui recopie un gabarit, sous lui sur l'etabli (les recettes de recopie de Minecraft).
pub fn base(k: usize) -> Id {
    use crate::blocks as b;
    use crate::ishi::{self, block};
    let id = match k {
        DUNE => block(ishi::SAGAN),
        WILD => block(ishi::MURAILLE_MOUSSUE),
        WARD | SILENCE => block(ishi::ARDOISE_MURAILLE),
        EYE => b::ZENITH_STONE,
        TIDE => block(ishi::RYUGU),
        SNOUT => block(ishi::KURO),
        RIB => b::ABYSS_ROCK,
        SPIRE => block(ishi::JADE),
        WAYFINDER | SHAPER | RAISER | HOST => b::SUYAKI,
        FLOW => return it::KAMA_E,
        BOLT => crate::copper::id(crate::copper::BLOCK, 0, false),
        _ => b::COBBLE,
    };
    id as Id
}

/// Les matieres : (objet, couleur de la laque).
pub const MATERIALS: [(Id, [u8; 3]); 11] = [
    (it::EMBER_CRYSTAL, [236, 226, 212]),
    (it::IRON_INGOT, [206, 212, 220]),
    (it::TAMAHAGANE, [86, 66, 74]),
    (it::VOLT_DUST, [204, 36, 32]),
    (it::COPPER_INGOT, [216, 122, 76]),
    (it::GOLD_INGOT, [242, 198, 64]),
    (it::KOBAN, [44, 194, 96]),
    (it::DIAMOND, [104, 230, 222]),
    (it::GUNJO, [44, 74, 184]),
    (it::SUISHO, [156, 96, 206]),
    (it::URUSHI_RENGA, [226, 112, 34]),
];

/// La matiere d'un objet.
pub fn material_of(id: Id) -> Option<usize> {
    MATERIALS.iter().position(|m| m.0 == id)
}

/// La matiere d'armure (rang de `items::armor`) qui rend une matiere de laque plus sombre.
fn same_tier(mat: usize) -> Option<u8> {
    match mat {
        1 => Some(2),
        2 => Some(5),
        4 => Some(6),
        5 => Some(3),
        7 => Some(4),
        _ => None,
    }
}

/// La parure d'un motif laque de cette matiere.
pub fn pack(pattern: usize, mat: usize) -> u64 {
    (pattern as u64 + 1) | (mat as u64) << 8
}

/// Le motif et la matiere d'une parure, s'il y en a un.
pub fn unpack(art: u64) -> Option<(usize, usize)> {
    let (p, m) = ((art & 0xFF) as usize, (art >> 8 & 0xFF) as usize);
    (p >= 1 && p <= PATTERNS && m < MATERIALS.len()).then(|| (p - 1, m))
}

/// Une piece se garnit-elle ?
pub fn trimmable(id: Id) -> bool {
    it::armor(id).is_some()
}

/// La garniture d'une piece portee, telle qu'on l'annonce (0 : aucune).
pub fn code(st: Option<Stack>) -> u16 {
    st.filter(|s| trimmable(s.id) && unpack(s.art).is_some()).map_or(0, |s| (s.art & 0xFFFF) as u16)
}

/// La couleur de la laque sur la piece `armor`.
pub fn color(mat: usize, armor: Id) -> [u8; 3] {
    let c = MATERIALS[mat.min(MATERIALS.len() - 1)].1;
    if same_tier(mat).is_some_and(|t| it::armor(armor).is_some_and(|a| a.1 == t)) {
        c.map(|v| (v as f32 * 0.62) as u8)
    } else {
        c
    }
}

/// Ce que forge la kajiba avec un gabarit maki-e (SmithingTrimRecipe.assemble).
pub fn smith(template: Stack, base: Stack, addition: Stack) -> Option<Stack> {
    let (p, m) = (pattern_of(template.id)?, material_of(addition.id)?);
    if !trimmable(base.id) {
        return None;
    }
    // La couleur d'un cuir teint (au-dessus des seize bits de la garniture) reste.
    let art = pack(p, m);
    (base.art & 0xFFFF != art).then_some(Stack { n: 1, art: (base.art & !0xFFFF) | art, ..base })
}

/// Le dessin de chaque motif sur une face de piece : des traits [centre x, centre y, demi-largeur, demi-hauteur], la
/// face allant de -1 a 1 dans chaque sens (y vers le haut).
pub const MOTIFS: [&[[f32; 4]]; PATTERNS] = [
    // Bannin : deux bandes, en haut et en bas.
    &[[0.0, 0.78, 1.0, 0.09], [0.0, -0.78, 1.0, 0.09]],
    // Sakyu : la crete d'une dune, en escalier.
    &[[-0.6, -0.35, 0.32, 0.09], [0.0, 0.0, 0.32, 0.09], [0.6, 0.35, 0.32, 0.09]],
    // Kaigan : la vague, sa ligne et ses deux cretes.
    &[[0.0, -0.68, 1.0, 0.09], [-0.5, -0.45, 0.16, 0.14], [0.5, -0.45, 0.16, 0.14], [0.0, 0.3, 0.5, 0.07]],
    // Mori : des tiges de bambou inegales.
    &[[-0.55, -0.05, 0.08, 0.8], [0.05, 0.15, 0.08, 0.6], [0.6, -0.2, 0.08, 0.55]],
    // Mamori : la croix du gardien.
    &[[0.0, 0.0, 0.08, 0.9], [0.0, 0.32, 0.62, 0.08]],
    // Me : l'oeil, en losange.
    &[[0.0, 0.0, 0.34, 0.1], [0.0, 0.0, 0.1, 0.3], [0.0, 0.0, 0.18, 0.18]],
    // Akuryo : les ailes en V.
    &[[-0.48, 0.34, 0.12, 0.1], [-0.24, 0.06, 0.12, 0.1], [0.0, -0.22, 0.12, 0.1], [0.24, 0.06, 0.12, 0.1], [0.48, 0.34, 0.12, 0.1]],
    // Shio : la maree, deux lignes d'eau.
    &[[0.0, 0.12, 1.0, 0.08], [0.0, -0.42, 0.7, 0.08]],
    // Hana : le groin, deux narines sur un trait.
    &[[-0.34, 0.22, 0.14, 0.14], [0.34, 0.22, 0.14, 0.14], [0.0, -0.3, 0.42, 0.08]],
    // Abara : les cotes, trois de chaque cote.
    &[[-0.55, 0.5, 0.34, 0.07], [-0.55, 0.0, 0.34, 0.07], [-0.55, -0.5, 0.34, 0.07], [0.55, 0.5, 0.34, 0.07], [0.55, 0.0, 0.34, 0.07], [0.55, -0.5, 0.34, 0.07]],
    // To : la fleche d'une pagode.
    &[[0.0, -0.1, 0.08, 0.8], [0.0, 0.72, 0.24, 0.08], [0.0, 0.3, 0.4, 0.07]],
    // Michishirube : le cadre du guide.
    &[[0.0, 0.86, 1.0, 0.07], [0.0, -0.86, 1.0, 0.07], [-0.92, 0.0, 0.07, 0.86], [0.92, 0.0, 0.07, 0.86]],
    // Takumi : deux coins d'equerre.
    &[[-0.68, 0.72, 0.28, 0.08], [-0.88, 0.5, 0.08, 0.28], [0.68, -0.72, 0.28, 0.08], [0.88, -0.5, 0.08, 0.28]],
    // Shijima : un carre de silence au milieu.
    &[[0.0, 0.42, 0.42, 0.07], [0.0, -0.42, 0.42, 0.07], [-0.42, 0.0, 0.07, 0.42], [0.42, 0.0, 0.07, 0.42]],
    // Sodate : la pousse qui monte.
    &[[-0.32, -0.12, 0.12, 0.1], [0.0, 0.18, 0.12, 0.1], [0.32, -0.12, 0.12, 0.1], [0.0, -0.55, 0.08, 0.32]],
    // Aruji : quatre points d'accueil.
    &[[-0.46, 0.46, 0.12, 0.12], [0.46, 0.46, 0.12, 0.12], [-0.46, -0.46, 0.12, 0.12], [0.46, -0.46, 0.12, 0.12]],
    // Nagare : le courant qui s'enroule.
    &[[0.0, 0.62, 0.6, 0.07], [0.55, 0.22, 0.07, 0.4], [0.0, -0.2, 0.52, 0.07], [-0.45, 0.12, 0.07, 0.3]],
    // Inazuma : l'eclair en zigzag.
    &[[-0.2, 0.62, 0.36, 0.08], [0.1, 0.26, 0.08, 0.32], [-0.1, -0.06, 0.3, 0.08], [0.16, -0.42, 0.08, 0.32]],
];

/// L'info-bulle : un gabarit dit a quoi il sert ; une piece garnie, son motif et sa matiere.
pub fn lines(st: &Stack) -> Vec<String> {
    if pattern_of(st.id).is_some() {
        return vec!["Gabarit de forge".into(), "Pour : les pièces d'armure".into(), "Avec : lingots et cristaux".into()];
    }
    match unpack(st.art).filter(|_| trimmable(st.id)) {
        Some((p, m)) => vec!["Garniture maki-e :".into(), format!("  {} ({})", NAMES[p], it::name(MATERIALS[m].0).to_lowercase())],
        None => Vec::new(),
    }
}

pub fn name(id: Id) -> Option<String> {
    pattern_of(id).map(|k| format!("Gabarit maki-e {}", NAMES[k]))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D16m : la forge laque le motif, de la couleur de la matiere ; deux fois la meme, non ; la recopie ; la parure
    /// annoncee.
    #[test]
    fn the_makie_trims_lacquer_the_armor() {
        let helm = Stack { dur: 50, ench: crate::ench::Ench::NONE.with(crate::ench::UNBREAKING, 2), ..Stack::new(it::armor_id(it::HEAD, 4), 1) };
        let out = smith(Stack::new(template(BOLT), 1), helm, Stack::new(it::GOLD_INGOT, 5)).unwrap();
        assert_eq!((out.id, out.n, out.dur, out.ench), (helm.id, 1, 50, helm.ench));
        assert_eq!(unpack(out.art), Some((BOLT, 5)));
        // La meme garniture ne se reforge pas ; une autre matiere, si.
        assert!(smith(Stack::new(template(BOLT), 1), out, Stack::new(it::GOLD_INGOT, 1)).is_none());
        assert!(smith(Stack::new(template(BOLT), 1), out, Stack::new(it::DIAMOND, 1)).is_some());
        // Ni la robe de plumes, ni une epee, ni du charbon.
        assert!(smith(Stack::new(template(EYE), 1), Stack::new(it::HAGOROMO, 1), Stack::new(it::DIAMOND, 1)).is_none());
        assert!(smith(Stack::new(template(EYE), 1), Stack::new(it::tool_id(it::SWORD, 3), 1), Stack::new(it::DIAMOND, 1)).is_none());
        assert!(smith(Stack::new(template(EYE), 1), helm, Stack::new(it::COAL, 1)).is_none());
        // La carapace de kappa se garnit.
        assert!(smith(Stack::new(template(TIDE), 1), Stack::new(it::KAPPA_SHELL, 1), Stack::new(it::GUNJO, 1)).is_some());
        // La kajiba la forge ; les gabarits sont des objets nommes, empilables.
        let k = crate::kajiba::result(Some(Stack::new(template(BOLT), 2)), Some(helm), Some(Stack::new(it::GOLD_INGOT, 1)));
        assert_eq!(k.map(|s| s.art), Some(out.art));
        assert!(crate::kajiba::accepts(0, template(SENTRY)) && crate::kajiba::accepts(1, it::KAPPA_SHELL) && crate::kajiba::accepts(2, it::SUISHO));
        assert_eq!(it::name(template(SNOUT)), "Gabarit maki-e Hana");
        assert_eq!(it::max_stack(template(SNOUT)), 64);
        // Sur une armure d'or, l'or est plus sombre ; sur le diamant, non.
        assert!(color(5, it::armor_id(it::BODY, 3))[0] < MATERIALS[5].1[0]);
        assert_eq!(color(5, it::armor_id(it::BODY, 4)), MATERIALS[5].1);
        // Annoncee : sur une piece d'armure seulement.
        assert_eq!(code(Some(out)), out.art as u16);
        assert_eq!(code(Some(Stack { art: out.art, ..Stack::new(it::STICK, 1) })), 0);
        // L'etabli recopie chaque gabarit avec son bloc.
        let d = Some(Stack::new(it::DIAMOND, 1));
        for k in 0..PATTERNS {
            let g = vec![d, Some(Stack::new(template(k), 1)), d, d, Some(Stack::new(base(k), 1)), d, d, d, d];
            assert_eq!(crate::craft::result(&g), Some(Stack::new(template(k), 2)), "{}", NAMES[k]);
        }
        assert!(MOTIFS.iter().all(|m| !m.is_empty() && m.iter().all(|r| r[0].abs() <= 1.0 && r[1].abs() <= 1.0)));
    }
}
