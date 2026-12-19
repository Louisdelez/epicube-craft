//! Les objets, concus piece par piece.
//!
//! Unite : le seizieme de bloc. x a droite, y vers le haut (0 = la base), z vers celui qui regarde.
//! Un outil se construit debout, manche en bas ; un objet pose se construit sur son socle.
use crate::items3d::{m, ma, mp, Kit, Mat, Pat, Pose};
use shared::items::*;

// Matieres communes.
const WOOD: Mat = mp(0xA87448, Pat::Grain);
const DARKWOOD: Mat = mp(0x6E4630, Pat::Grain);
const HINOKI: Mat = mp(0xD8B27A, Pat::Grain);
const BAMBOO: Mat = ma(0xB4BC62, 0x6F7A34, Pat::Bands);
const STRAW: Mat = ma(0xDDBD6C, 0xA8843E, Pat::Bands);
const STEEL: Mat = mp(0xD2D9E2, Pat::Metal);
const IRON: Mat = mp(0x565C6A, Pat::Speck);
const GOLD: Mat = mp(0xE8B93A, Pat::Metal);
const COPPER: Mat = mp(0xC47A4A, Pat::Metal);
const RED: Mat = m(0xC0362C);
const LACQUER: Mat = mp(0x8E2A26, Pat::Metal);
const BLACK: Mat = mp(0x2C2A36, Pat::Metal);
const PAPER: Mat = m(0xF4EBD6);
const WHITE: Mat = m(0xF6F4EE);
const IVORY: Mat = mp(0xEDE6D2, Pat::Speck);
const RICE: Mat = mp(0xF7F4EA, Pat::Speck);
const SEAWEED: Mat = ma(0x24382C, 0x3E5A44, Pat::Dots);
const LEAF: Mat = mp(0x4E9A3E, Pat::Grain);
const INK: Mat = m(0x1E1C28);

/// Lame ou tete de l'outil selon le materiau : bois, pierre, fer, diamant, tamahagane, akagane, or.
fn head(tier: u8) -> Mat {
    [
        mp(0xC49A62, Pat::Grain),
        mp(0x8E9098, Pat::Speck),
        mp(0xD5DBE3, Pat::Metal),
        mp(0x6FE3E0, Pat::Metal),
        mp(0x4C62A0, Pat::Metal),
        mp(0xE88A5A, Pat::Metal),
        mp(0xFFD24A, Pat::Metal),
    ][tier as usize]
}

/// Dos de la lame, plus sombre que le tranchant.
fn spine(tier: u8) -> Mat {
    [
        mp(0x9A7446, Pat::Grain),
        mp(0x6C6E78, Pat::Speck),
        mp(0x8E96A6, Pat::Metal),
        mp(0x3FA8AE, Pat::Metal),
        mp(0x2A3460, Pat::Metal),
        mp(0xA8502E, Pat::Metal),
        mp(0xC08A1E, Pat::Metal),
    ][tier as usize]
}

/// Ligature de l'outil : chanvre, cuir, cordon rouge, or, soie violette, cordon vert-de-gris, soie rouge.
fn binding(tier: u8) -> Mat {
    [m(0xE4D8B4), m(0x5E4A3A), m(0xC0362C), mp(0xE8B93A, Pat::Metal), m(0x9A6AE8), m(0x4FA88A), m(0xC0362C)][tier as usize]
}

/// Les etiquettes des vingt-deux rekōdo, et l'encre de leur titre.
const DISC_LABELS: [u32; 22] = [
    0xE8D8A0, 0x7EC86A, 0xE06A3C, 0xE8C83A, 0x5EC0B8, 0x8E6AD8, 0xD86AA8, 0x2E2A30, 0xF2F0EA, 0x4E9A3E, 0x6A4A30, 0x6AB0E8,
    0xC83A2E, 0x2E4A8A, 0x2E9A8A, 0xC89A5A, 0x5A6A7A, 0xE8A23A, 0xF0C8D8, 0x8AC8E8, 0xF07A2A, 0xF0E06A,
];
const DISC_INKS: [u32; 2] = [0x1E1C28, 0xF6F4EE];

/// Facon de presenter l'objet.
pub fn pose(id: Id) -> Pose {
    if tool(id).is_some() {
        return Pose::Tool;
    }
    if let Some((slot, _)) = armor(id) {
        return if slot == FEET { Pose::Thing } else { Pose::Flat };
    }
    match id {
        YUMI => Pose::Roll(-28.0),
        YARI | NAGINATA | TANTO | TETSUBO | KUNAI | ARROW | YAKITORI | SHEARS | DOKYU => Pose::Tool,
        _ if hoko(id).is_some() => Pose::Tool,
        FISHING_ROD | DAIKON_STICK | REISHI_STICK => Pose::Roll(-24.0),
        BAJO_LEATHER | BAJO_IRON | BAJO_GOLD | BAJO_DIAMOND | BAJO_TAMAHAGANE | BAJO_COPPER => Pose::Flat,
        STICK | FEATHER | BONE | HONOO_BO | shared::meirei::SHIRABE_BO => Pose::Roll(-38.0),
        shared::meirei::GURUMA => Pose::Flat,
        CARROT_ITEM => Pose::Roll(-34.0),
        _ if shared::nobori::katagami(id).is_some() => Pose::Flat,
        _ if shared::chikuonki::disc(id).is_some() || id == shared::chikuonki::KAKERA => Pose::Flat,
        _ if shared::hakkutsu::motif(id).is_some() => Pose::Flat,
        shared::hakkutsu::HAKE => Pose::Roll(-24.0),
        CART | FUGU | DIAMOND | RAW_MEAT | COOKED_MEAT | RAW_MUTTON | COOKED_MUTTON | ROTTEN | SHIELD | KOBAN | HAGOROMO | LEATHER | STRING | WHEAT_ITEM | TEA_LEAF | RAW_FISH | COOKED_FISH | COOKED_SABA | RAW_SAKE | NETTAIGYO | EDAMAME | KABOCHA_SLICE | SUIKA_SLICE | ROAST_KABOCHA | LIGHTER | WASHI | EZU | EZU_SHIRO | BOOK | WRITABLE_BOOK | WRITTEN_BOOK | MAKIMONO | TOKKURI | POTION | SPLASH_POTION | LINGERING_POTION | GOLDEN_DAIKON | USAGI_FOOT | RAW_USAGI | COOKED_USAGI | USAGI_HIDE | HORAGAI | UMIGAME_UROKO | SENZANKO_UROKO | OKAMI_YOROI | EMBER_CREAM | KUROMITSU | KAPPA_SHELL | GOLDEN_KABOCHA | SPIDER_EYE | FERMENTED_EYE | YUREI_TEAR | YUREI_VEIL | MOCHI | RYUJIN_BREATH | HACHIMITSU | MITSURO | LOCKED_SLOT | XP_BOTTLE | FUNE | CHEST_CART | HOPPER_CART | TNT_CART | FURNACE_CART | CHEST_FUNE | shared::kaseki::DENSHO => Pose::Flat,
        _ => Pose::Thing,
    }
}

/// Part de la case que l'icone remplit : les petits objets restent petits.
pub fn fill(id: Id) -> f32 {
    match id {
        TANTO | KUNAI => 0.8,
        EGG | SEEDS | SOY_BEANS | KABOCHA_SEEDS | KABU_SEEDS | SUIKA_SEEDS | FLINT | TAMA_SHARD | APPLE | KIN_RINGO | KIN_RINGO_KAMI | PEACH | PEARL | TOFU | GREEN_TEA => 0.84,
        _ => 1.0,
    }
}

/// Un pochoir katagami : une feuille de washi brunie au jus de kaki, ajouree du motif qu'elle sert a teindre
/// (les jours traversent la feuille : on les voit des deux cotes).
fn katagami_model(k: &mut Kit, pattern: u8) {
    use shared::nobori as n;
    use std::f32::consts::TAU;
    let (paper, cut) = (m(0x8A5A34), m(0xF2EAD6));
    k.b([0.0, 8.0, 0.0], [11.2, 13.6, 0.3], paper);
    // Un jour (clair), et ce qui reste de papier au milieu d'un jour.
    let open = |k: &mut Kit, c: [f32; 2], s: [f32; 2]| k.b([c[0], c[1], 0.0], [s[0], s[1], 0.5], cut);
    let kept = |k: &mut Kit, c: [f32; 2], s: [f32; 2]| k.b([c[0], c[1], 0.0], [s[0], s[1], 0.62], paper);
    match pattern {
        n::YAMAGATA => {
            k.line(&[[-4.4, 10.4], [-2.2, 12.6], [0.0, 10.4], [2.2, 12.6], [4.4, 10.4]], 0.8, 0.5, cut);
            k.line(&[[-4.4, 5.6], [-2.2, 3.4], [0.0, 5.6], [2.2, 3.4], [4.4, 5.6]], 0.8, 0.5, cut);
        }
        n::ISHIGAKI => {
            for y in [5.0, 8.0, 11.0] {
                open(k, [0.0, y], [8.8, 0.6]);
            }
            for (x, y) in [(-2.2, 9.5), (2.2, 9.5), (0.0, 6.5), (0.0, 12.2), (-2.2, 3.8), (2.2, 3.8)] {
                open(k, [x, y], [0.6, if y > 12.0 || y < 4.0 { 1.8 } else { 2.4 }]);
            }
        }
        n::CHOCHIN => {
            // La lanterne : son chapeau, sa panse, son oeil et sa gueule fendue.
            open(k, [0.0, 12.6], [3.0, 0.8]);
            open(k, [0.0, 11.6], [5.2, 1.2]);
            open(k, [0.0, 8.4], [6.8, 5.2]);
            open(k, [0.0, 5.2], [5.2, 1.2]);
            open(k, [0.9, 3.6], [1.6, 2.2]);
            kept(k, [0.0, 9.6], [2.2, 1.8]);
            kept(k, [0.0, 6.8], [4.6, 0.6]);
        }
        n::DOKURO => {
            open(k, [0.0, 9.8], [6.4, 5.0]);
            open(k, [0.0, 6.2], [4.2, 2.6]);
            for sx in [-1.0f32, 1.0] {
                kept(k, [sx * 1.6, 9.6], [1.7, 1.7]);
                kept(k, [sx * 0.9, 5.6], [0.4, 1.4]);
            }
            kept(k, [0.0, 7.6], [0.9, 1.0]);
        }
        n::KIKU => {
            open(k, [0.0, 8.0], [2.4, 2.4]);
            for i in 0..8 {
                let a = i as f32 * TAU / 8.0;
                k.r([-a.sin() * 3.3, 8.0 + a.cos() * 3.3, 0.0], [1.5, 3.0, 0.5], cut, [0.0, 0.0, a.to_degrees()]);
            }
        }
        n::TOMOE => {
            // Trois virgules : la tete pres du centre, la queue qui file le long du bord.
            for i in 0..3 {
                let at = |r: f32, deg: f32| {
                    let a = (90.0 + i as f32 * 120.0 + deg).to_radians();
                    [r * a.cos(), 8.0 + r * a.sin()]
                };
                let head = at(1.9, 0.0);
                open(k, head, [2.3, 2.3]);
                k.seg(head, at(3.5, 55.0), 1.5, 0.5, cut);
                k.seg(at(3.5, 55.0), at(4.0, 105.0), 1.0, 0.5, cut);
                k.seg(at(4.0, 105.0), at(4.1, 150.0), 0.6, 0.5, cut);
            }
        }
        n::GLOBE => {
            let ring: Vec<[f32; 2]> = (0..=8).map(|i| i as f32 * TAU / 8.0 + TAU / 16.0).map(|a| [4.2 * a.cos(), 8.0 + 4.2 * a.sin()]).collect();
            k.line(&ring, 0.7, 0.5, cut);
            open(k, [0.0, 8.0], [7.8, 0.6]);
            open(k, [0.0, 8.0], [0.6, 7.8]);
            for y in [5.8, 10.2] {
                open(k, [0.0, y], [6.0, 0.5]);
            }
        }
        n::INOSHISHI => {
            // Le sanglier : sa tete, ses oreilles, son groin, ses defenses.
            open(k, [0.0, 9.6], [6.6, 4.4]);
            open(k, [0.0, 6.0], [4.4, 3.0]);
            for sx in [-1.0f32, 1.0] {
                open(k, [sx * 3.0, 12.4], [1.5, 1.8]);
                kept(k, [sx * 1.9, 10.4], [0.9, 0.9]);
                kept(k, [sx * 1.0, 6.0], [0.9, 1.1]);
                k.seg([sx * 2.9, 5.0], [sx * 4.0, 7.6], 0.7, 0.5, cut);
            }
            kept(k, [0.0, 7.5], [4.4, 0.4]);
        }
        n::UZUMAKI => {
            let pts: Vec<[f32; 2]> = (0..=20).map(|i| i as f32 / 20.0).map(|f| ((f * 2.5 * TAU), 0.5 + 3.9 * f)).map(|(a, r)| [r * a.cos(), 8.0 + r * a.sin()]).collect();
            k.line(&pts, 0.8, 0.5, cut);
        }
        _ => {
            // Le vent : deux bourrasques qui s'enroulent, l'une vers le haut, l'autre vers le bas.
            k.line(&[[-4.4, 9.4], [1.8, 9.4], [3.4, 10.2], [3.6, 11.6], [2.6, 12.6], [1.4, 12.2], [1.2, 11.2]], 0.8, 0.5, cut);
            k.line(&[[4.4, 6.6], [-1.8, 6.6], [-3.4, 5.8], [-3.6, 4.4], [-2.6, 3.4], [-1.4, 3.8], [-1.2, 4.8]], 0.8, 0.5, cut);
        }
    }
}

/// Manche droit, avec son talon.
fn shaft(k: &mut Kit, len: f32) {
    k.b([0.0, len / 2.0 + 0.4, 0.0], [1.4, len - 0.8, 1.4], WOOD);
    k.b([0.0, 0.5, 0.0], [1.8, 1.0, 1.8], DARKWOOD);
}

/// Lame courbe a un seul tranchant, passant par `pts` : dos sombre, tranchant clair, pointe.
fn blade(k: &mut Kit, pts: &[[f32; 2]], w: f32, tier: u8) {
    let n = pts.len() - 1;
    for (i, p) in pts.windows(2).enumerate() {
        let (dx, dy) = (p[1][0] - p[0][0], p[1][1] - p[0][1]);
        let l = (dx * dx + dy * dy).sqrt().max(0.01);
        // Normale vers le tranchant (a droite d'une lame qui monte).
        let (nx, ny) = (dy / l, -dx / l);
        let (e, last) = (0.12, i + 1 == n);
        let (a, b) = ([p[0][0] - dx * e, p[0][1] - dy * e], [p[1][0] + dx * e, p[1][1] + dy * e]);
        let taper = if last { 0.62 } else { 1.0 };
        let (wm, we) = (w * 0.42 * taper, w * 0.58 * taper);
        let off = |q: [f32; 2], o: f32| [q[0] + nx * o, q[1] + ny * o];
        k.seg(off(a, -we / 2.0), off(b, -we / 2.0), wm, 0.6, spine(tier));
        k.seg(off(a, wm / 2.0), off(b, wm / 2.0), we, 0.4, head(tier));
        if last {
            // Pointe.
            let tip = [p[1][0] + dx / l * 0.7 - nx * 0.25, p[1][1] + dy / l * 0.7 - ny * 0.25];
            k.seg(off(p[1], -0.2), tip, w * 0.42, 0.4, head(tier));
        }
    }
}

/// Monture de sabre : pommeau, poignee tressee longue de `len`, garde, collet. Renvoie la hauteur ou part la lame.
fn hilt(k: &mut Kit, len: f32, guard: f32, tier: u8) -> f32 {
    let wrap = [0x3A2A22, 0x4A5060, 0x8E2A26, 0x1F6A6A, 0x5A3A8E, 0x2E6A5A, 0xF2F0EA][tier as usize];
    k.b([0.0, 0.4, 0.0], [1.7, 0.8, 1.3], GOLD);
    k.b([0.0, 0.8 + len / 2.0, 0.0], [1.4, len, 1.0], ma(wrap, 0xECE2C6, Pat::Wrap));
    k.b([0.0, 1.0 + len, 0.0], [1.7, 0.5, 1.3], GOLD);
    let tsuba = match tier {
        3 | 6 => GOLD,
        4 => ma(0x2C2A36, 0xE8B93A, Pat::Dots),
        5 => COPPER,
        _ => IRON,
    };
    k.b([0.0, 1.5 + len, 0.0], [guard, 0.6, guard * 0.78], tsuba);
    k.b([0.0, 2.2 + len, 0.0], [1.25, 0.9, 0.8], COPPER);
    2.6 + len
}

fn tool_model(k: &mut Kit, kind: u8, tier: u8) {
    let (h, s, bind) = (head(tier), spine(tier), binding(tier));
    match kind {
        PICK => {
            shaft(k, 13.6);
            k.b([0.0, 13.7, 0.0], [2.4, 2.2, 2.2], s);
            for sx in [-1.0f32, 1.0] {
                k.r([sx * 3.0, 13.4, 0.0], [4.4, 1.7, 1.5], h, [0.0, 0.0, -sx * 16.0]);
                k.r([sx * 6.1, 12.0, 0.0], [3.0, 1.2, 1.1], h, [0.0, 0.0, -sx * 34.0]);
            }
            k.b([0.0, 12.1, 0.0], [1.9, 0.8, 1.9], bind);
        }
        AXE => {
            shaft(k, 14.4);
            k.b([0.0, 12.4, 0.0], [2.3, 3.4, 2.1], s);
            k.b([-1.6, 12.4, 0.0], [1.0, 2.2, 1.7], s);
            k.b([2.7, 12.5, 0.0], [3.2, 4.2, 1.0], h);
            k.b([3.4, 10.0, 0.0], [1.8, 1.4, 0.9], h);
            k.b([4.8, 12.0, 0.0], [1.2, 6.2, 0.6], h);
            k.b([0.0, 10.2, 0.0], [1.9, 0.8, 1.9], bind);
        }
        SHOVEL => {
            k.b([0.0, 5.6, 0.0], [1.4, 9.6, 1.4], WOOD);
            k.b([0.0, 0.6, 0.0], [3.6, 1.2, 1.3], DARKWOOD);
            k.b([0.0, 10.6, 0.0], [1.9, 1.6, 1.7], s);
            k.b([0.0, 12.9, 0.0], [4.6, 3.6, 0.8], h);
            k.b([0.0, 15.0, 0.0], [3.4, 1.0, 0.8], h);
            k.b([0.0, 15.8, 0.0], [1.8, 0.7, 0.7], h);
            k.b([0.0, 12.6, 0.3], [0.8, 3.2, 0.6], s);
            k.b([0.0, 9.6, 0.0], [1.8, 0.7, 1.8], bind);
        }
        HOE => {
            shaft(k, 14.6);
            k.b([0.0, 13.7, 0.0], [2.1, 1.9, 2.1], s);
            k.b([1.9, 13.7, 0.0], [2.2, 1.1, 1.5], s);
            k.r([3.5, 11.3, 0.0], [0.9, 5.4, 3.8], h, [0.0, 0.0, -10.0]);
            k.b([0.0, 12.3, 0.0], [1.9, 0.8, 1.9], bind);
        }
        _ => {
            if tier == 0 {
                // Bokken : un sabre d'entrainement, tout en bois.
                k.b([0.0, 2.8, 0.0], [1.4, 5.2, 1.1], DARKWOOD);
                k.b([0.0, 0.4, 0.0], [1.6, 0.8, 1.2], DARKWOOD);
                k.b([0.0, 5.6, 0.0], [1.8, 0.5, 1.4], m(0xE4D8B4));
                k.line(&[[0.0, 5.6], [-0.1, 9.0], [-0.5, 12.4], [-1.4, 15.4]], 1.3, 0.8, h);
                k.seg([-1.4, 15.4], [-1.9, 16.2], 0.9, 0.7, h);
            } else {
                let y = hilt(k, 4.2, 3.6, tier);
                blade(k, &[[0.0, y], [-0.1, y + 3.2], [-0.6, y + 6.3], [-1.6, y + 9.0]], 1.5, tier);
            }
        }
    }
}

/// Poudre en petit tas sur une feuille de papier plie.
fn powder(k: &mut Kit, mat: Mat) {
    k.r([0.0, 0.25, 0.0], [11.0, 0.5, 9.0], PAPER, [0.0, 14.0, 0.0]);
    k.b([0.0, 1.0, 0.0], [7.0, 1.0, 5.6], mat);
    k.b([0.0, 1.9, 0.0], [5.0, 0.9, 4.0], mat);
    k.b([0.0, 2.7, 0.0], [3.0, 0.8, 2.4], mat);
    k.b([0.2, 3.3, 0.0], [1.4, 0.6, 1.2], mat);
    for (x, z) in [(-4.2, 2.6), (4.0, -2.8), (3.4, 3.0), (-3.6, -3.2)] {
        k.b([x, 0.8, z], [0.7, 0.6, 0.7], mat);
    }
}

/// Petit tas de graines de taille `s`.
fn grains(k: &mut Kit, s: [f32; 3], mat: Mat) {
    let spots: [(f32, f32, f32, f32); 9] = [
        (-2.6, 0.0, -1.4, 20.0),
        (0.2, 0.0, -2.4, -35.0),
        (2.8, 0.0, -0.8, 60.0),
        (-1.6, 0.0, 1.8, -15.0),
        (1.4, 0.0, 1.6, 40.0),
        (3.6, 0.0, 2.6, -60.0),
        (-0.8, 1.0, -0.4, 75.0),
        (1.2, 1.0, 0.2, -25.0),
        (0.2, 2.0, 0.0, 30.0),
    ];
    for (x, layer, z, yaw) in spots {
        k.r([x, s[1] / 2.0 + layer * s[1] * 0.9, z], s, mat, [0.0, yaw, 0.0]);
    }
}

/// Lingot : une barre a pans, frappee d'un sceau.
fn ingot(k: &mut Kit, mat: Mat, seal: Mat) {
    k.b([0.0, 1.1, 0.0], [10.0, 2.2, 5.0], mat);
    k.b([0.0, 2.9, 0.0], [8.4, 1.4, 3.6], mat);
    k.b([0.0, 3.65, 0.0], [2.6, 0.2, 1.6], seal);
}

/// Un minerai brut : un morceau de roche bosselee ou le metal affleure en plaques.
fn raw_ore(k: &mut Kit, rock: Mat, metal: Mat) {
    k.r([0.0, 3.0, 0.0], [8.0, 5.6, 6.4], rock, [0.0, 15.0, 6.0]);
    k.r([-2.6, 5.0, 0.8], [4.6, 4.2, 4.4], rock, [8.0, -20.0, -10.0]);
    k.r([2.8, 4.4, -0.6], [4.0, 3.8, 4.0], rock, [0.0, 35.0, 14.0]);
    k.r([0.6, 6.4, 1.0], [3.4, 1.4, 3.0], metal, [0.0, 20.0, 4.0]);
    k.r([-2.6, 2.6, 2.9], [2.6, 2.2, 1.0], metal, [0.0, -10.0, 0.0]);
    k.r([3.4, 2.0, 2.0], [2.0, 1.8, 1.2], metal, [0.0, 30.0, 0.0]);
    k.r([-3.4, 6.6, -0.6], [1.6, 1.2, 1.6], metal, [0.0, 10.0, 18.0]);
}

/// Des pepites : trois grains de metal fondu, l'un sur les deux autres.
fn nuggets(k: &mut Kit, mat: Mat) {
    k.r([-1.8, 1.4, 0.6], [3.6, 2.8, 3.2], mat, [0.0, 25.0, 10.0]);
    k.r([2.0, 1.1, -0.8], [3.0, 2.2, 2.8], mat, [10.0, -30.0, 0.0]);
    k.r([0.2, 3.4, 0.0], [2.6, 2.2, 2.4], mat, [0.0, 45.0, 20.0]);
}

/// Cristaux dresses sur leur gangue.
fn crystals(k: &mut Kit, mat: Mat, rock: Mat) {
    k.b([0.0, 0.7, 0.0], [7.0, 1.4, 5.6], rock);
    k.r([0.0, 5.4, 0.0], [2.6, 9.4, 2.6], mat, [0.0, 30.0, 0.0]);
    k.r([0.0, 10.6, 0.0], [1.5, 1.4, 1.5], mat, [0.0, 30.0, 0.0]);
    k.r([-2.7, 3.6, 0.6], [2.0, 6.4, 2.0], mat, [0.0, 10.0, 22.0]);
    k.r([2.7, 3.2, -0.4], [2.0, 5.8, 2.0], mat, [8.0, -20.0, -26.0]);
    k.r([1.0, 2.6, 2.2], [1.6, 4.4, 1.6], mat, [30.0, 0.0, -8.0]);
}

/// Eclats anguleux.
fn shards(k: &mut Kit, mat: Mat) {
    k.r([-0.6, 4.6, 0.0], [3.4, 8.4, 2.4], mat, [0.0, 20.0, -24.0]);
    k.r([2.4, 3.2, 0.6], [2.6, 5.6, 2.0], mat, [0.0, -12.0, 30.0]);
    k.r([-3.0, 1.8, 1.0], [2.2, 3.0, 1.6], mat, [0.0, 0.0, 52.0]);
    k.r([0.6, 1.2, -1.2], [3.6, 2.2, 2.4], mat, [0.0, 30.0, 6.0]);
}

/// Piece de viande en tranche : chair, bord de gras et os rond.
fn meat(k: &mut Kit, flesh: Mat, fat: Mat) {
    k.b([0.0, 4.6, 0.0], [10.4, 5.0, 3.0], flesh);
    k.b([0.0, 4.6, 0.0], [8.2, 7.6, 3.0], flesh);
    k.b([0.0, 4.6, 0.0], [9.4, 6.4, 3.1], flesh);
    k.b([-0.6, 8.5, 0.0], [6.4, 0.9, 3.2], fat);
    k.b([-4.3, 7.5, 0.0], [1.6, 1.5, 3.2], fat);
    k.b([-5.3, 5.0, 0.0], [0.9, 4.0, 3.2], fat);
    k.b([1.2, 4.4, 0.0], [2.4, 2.4, 3.4], IVORY);
    k.b([1.2, 4.4, 0.0], [1.0, 1.0, 3.6], m(0xC8A890));
    k.turn(0, [0.0, 0.0, -12.0], [0.0, 4.6, 0.0]);
}

/// Un cuissot d'usagi : la chair autour de son os.
fn haunch(k: &mut Kit, flesh: Mat, fat: Mat) {
    k.b([0.0, 8.4, 0.0], [5.6, 6.0, 3.0], flesh);
    k.b([0.0, 8.4, 0.0], [4.4, 7.2, 3.1], flesh);
    k.b([-1.2, 12.4, 0.0], [3.0, 1.0, 3.2], fat);
    k.b([0.0, 2.2, 0.0], [1.2, 2.4, 1.2], IVORY);
    k.b([0.0, 0.6, 0.0], [2.0, 1.0, 1.4], IVORY);
    k.turn(0, [0.0, 0.0, 18.0], [0.0, 8.0, 0.0]);
}

/// Seau japonais (oke) : douves, cercles de bambou et anse en bois.
fn pail(k: &mut Kit, content: Option<Mat>) {
    k.disc([0.0, 0.7, 0.0], 8.2, 1.0, HINOKI);
    k.hoop([0.0, 4.5, 0.0], 9.4, 8.0, 0.9, HINOKI);
    for y in [2.4, 6.6] {
        k.hoop([0.0, y, 0.0], 10.2, 0.9, 0.5, ma(0x6E7A34, 0x4E5420, Pat::Bands));
    }
    for sx in [-1.0, 1.0] {
        k.b([sx * 3.5, 10.0, 0.0], [0.9, 3.4, 2.2], HINOKI);
    }
    k.b([0.0, 11.2, 0.0], [7.8, 1.0, 1.2], WOOD);
    if let Some(c) = content {
        k.disc([0.0, 7.6, 0.0], 7.8, 0.6, c);
    }
}

/// Bol rond, evase, sur son pied. Renvoie la hauteur du contenu.
fn bowl(k: &mut Kit, mat: Mat, inner: Mat) -> f32 {
    k.disc([0.0, 0.5, 0.0], 4.2, 1.0, mat);
    k.disc([0.0, 1.4, 0.0], 6.8, 0.9, mat);
    k.hoop([0.0, 2.8, 0.0], 8.8, 2.0, 0.9, mat);
    k.hoop([0.0, 4.5, 0.0], 10.6, 1.6, 0.9, mat);
    k.disc([0.0, 2.0, 0.0], 6.6, 0.4, inner);
    4.4
}

/// Poisson couche, tete a gauche : corps fusele, ventre clair, queue fourchue.
fn fish(k: &mut Kit, back: Mat, belly: Mat, fin: Mat) {
    k.b([-5.0, 5.0, 0.0], [3.0, 4.2, 2.2], back);
    k.b([-6.9, 4.8, 0.0], [1.2, 2.6, 1.8], back);
    k.b([-1.4, 5.1, 0.0], [4.6, 5.0, 2.4], back);
    k.b([2.3, 5.0, 0.0], [3.4, 3.8, 2.0], back);
    k.b([4.7, 5.0, 0.0], [1.8, 2.4, 1.5], back);
    k.b([-2.4, 3.2, 0.0], [7.6, 1.5, 2.5], belly);
    k.b([2.4, 3.6, 0.0], [3.0, 1.1, 2.1], belly);
    k.r([6.6, 6.4, 0.0], [2.8, 1.8, 0.6], fin, [0.0, 0.0, 34.0]);
    k.r([6.6, 3.6, 0.0], [2.8, 1.8, 0.6], fin, [0.0, 0.0, -34.0]);
    k.b([-0.8, 8.0, 0.0], [4.4, 1.2, 0.5], fin);
    k.b([-1.2, 2.1, 0.0], [2.0, 1.0, 0.5], fin);
    for sz in [-1.0, 1.0] {
        k.b([-5.6, 5.6, sz * 1.05], [1.4, 1.4, 0.3], WHITE);
        k.b([-5.7, 5.6, sz * 1.15], [0.7, 0.7, 0.3], INK);
        k.b([-3.5, 4.9, sz * 1.2], [0.4, 3.0, 0.2], fin);
    }
}

/// Part de kabocha : croissant d'ecorce et de chair.
fn wedge(k: &mut Kit, rind: Mat, flesh: Mat) {
    k.line(&[[-6.0, 8.6], [-4.8, 4.2], [-2.0, 1.8], [2.0, 1.8], [4.8, 4.2], [6.0, 8.6]], 1.2, 3.2, rind);
    k.line(&[[-4.5, 8.6], [-3.5, 5.2], [-1.4, 3.5], [1.4, 3.5], [3.5, 5.2], [4.5, 8.6]], 2.0, 2.9, flesh);
    k.line(&[[-2.6, 8.4], [-1.8, 6.4], [0.0, 5.6], [1.8, 6.4], [2.6, 8.4]], 1.1, 2.4, ma(0xF4D488, 0xFFF0C0, Pat::Dots));
}

/// Fruit rond avec sa queue.
fn fruit(k: &mut Kit, mat: Mat, r: f32) {
    k.ball([0.0, r, 0.0], r, mat);
    k.seg([0.0, 2.0 * r - 0.4], [0.8, 2.0 * r + 1.8], 0.7, 0.7, DARKWOOD);
}

/// Matieres d'une armure : (plaques lacees, garniture, couleur du lacage).
fn armor_mats(tier: u8) -> (Mat, Mat, Mat) {
    match tier {
        0 => (mp(0xA06A3E, Pat::Speck), m(0x6E4630), m(0xE4D8B4)),
        1 => (ma(0xB8BE6A, 0x3A2A22, Pat::Bands), m(0x6F7A34), m(0x3A2A22)),
        2 => (ma(0x545A6A, 0xC0362C, Pat::Bands), STEEL, RED),
        3 => (ma(0xE8B93A, 0x8E2A26, Pat::Bands), m(0xFFE38A), m(0x8E2A26)),
        4 => (ma(0x5FDDD8, 0x2B6E9A, Pat::Bands), m(0xC8FAF4), m(0x2B6E9A)),
        // L'akagane : plaques de cuivre vif, liseres vert-de-gris, lacets noirs.
        6 => (ma(0xD8784A, 0x4FA88A, Pat::Bands), m(0x5FB898), m(0x2C2A36)),
        // Les mailles kusari : un treillis d'acier sombre, garni de clair, lace de bleu nuit.
        8 => (ma(0x848A94, 0x3C4250, Pat::Scales), m(0xC4C8D0), m(0x28305A)),
        _ => (ma(0x3A4878, 0xE8B93A, Pat::Bands), GOLD, GOLD),
    }
}

/// Piece d'armure. La tenue de cuir (matiere 0) est celle du voyageur : chapeau de paille, veste, hakama, sandales.
fn armor_model(k: &mut Kit, slot: u8, tier: u8) {
    let (plate, trim, lace) = armor_mats(tier);
    match (slot, tier) {
        (HEAD, 0) => {
            // Kasa : large chapeau conique en paille tressee, et sa jugulaire.
            for (y, d, h) in [(0.5, 16.0, 1.0), (1.6, 12.6, 1.2), (2.8, 9.0, 1.2), (4.0, 5.6, 1.2)] {
                k.disc([0.0, y, 0.0], d, h, STRAW);
            }
            k.b([0.0, 5.0, 0.0], [1.6, 0.9, 1.6], plate);
            k.disc([0.0, 0.2, 0.0], 16.4, 0.4, m(0xA8843E));
            for sx in [-1.0, 1.0] {
                k.b([sx * 3.0, -1.6, 0.0], [0.5, 3.6, 0.5], RED);
            }
        }
        (HEAD, _) => {
            // Kabuto : bol lisse, visiere, couvre-nuque a lames lacees, cornes du cimier.
            let bowl = m(plate.col);
            k.disc([0.0, 6.4, 0.0], 10.4, 3.4, bowl);
            k.disc([0.0, 9.0, 0.0], 9.0, 2.0, bowl);
            k.disc([0.0, 10.5, 0.0], 6.2, 1.2, bowl);
            k.b([0.0, 11.4, 0.0], [1.6, 0.8, 1.6], trim);
            k.b([0.0, 5.0, 4.4], [7.6, 0.8, 2.6], trim);
            for i in 0..3 {
                let f = i as f32;
                k.b([0.0, 4.0 - f * 1.4, -4.2 - f * 0.6], [10.0 + f * 2.4, 1.4, 1.4], plate);
                for sx in [-1.0, 1.0] {
                    k.b([sx * (5.2 + f * 1.2), 4.0 - f * 1.4, -0.6], [1.4, 1.4, 7.4], plate);
                }
            }
            for sx in [-1.0f32, 1.0] {
                k.segz([sx * 1.2, 7.4], [sx * 3.2, 11.4], 4.9, 1.2, 0.6, trim);
                k.segz([sx * 3.2, 11.0], [sx * 3.8, 14.6], 4.9, 1.0, 0.6, trim);
                k.b([sx * 4.4, 2.0, 2.8], [0.5, 3.4, 0.5], lace);
            }
            k.b([0.0, 7.8, 4.9], [2.2, 2.2, 0.6], trim);
        }
        (BODY, 0) => {
            // Veste de cuir croisee, ceinture de corde.
            k.b([0.0, 6.4, 0.0], [9.0, 9.6, 4.6], plate);
            for sx in [-1.0f32, 1.0] {
                k.b([sx * 6.2, 9.4, 0.0], [3.6, 3.8, 4.2], plate);
                k.b([sx * 3.0, 11.8, 0.0], [2.4, 1.4, 4.8], plate);
                k.segz([sx * 2.6, 11.6], [-sx * 1.0, 3.6], 2.4, 1.0, 0.4, lace);
            }
            k.b([0.0, 3.2, 0.0], [9.4, 1.2, 5.0], trim);
            k.b([1.6, 2.2, 2.6], [0.8, 2.2, 0.5], trim);
        }
        (BODY, _) => {
            // Cuirasse do : plastron lace, bretelles, epaulieres sode et jupe de plaques kusazuri.
            k.b([0.0, 7.4, 0.0], [9.0, 8.0, 5.0], plate);
            k.b([0.0, 11.8, 0.0], [5.0, 1.0, 5.2], trim);
            for sx in [-1.0, 1.0] {
                k.b([sx * 3.2, 12.4, 0.0], [2.0, 2.0, 5.4], lace);
                k.b([sx * 6.5, 9.6, 0.0], [3.4, 5.2, 5.6], plate);
                k.b([sx * 6.5, 12.4, 0.0], [3.6, 0.6, 5.8], trim);
            }
            k.b([0.0, 3.0, 0.0], [9.4, 1.0, 5.4], lace);
            for x in [-3.2, 0.0, 3.2] {
                k.b([x, 1.2, 2.3], [2.8, 2.8, 0.9], plate);
                k.b([x, 1.2, -2.3], [2.8, 2.8, 0.9], plate);
            }
            k.b([0.0, 8.4, 2.6], [2.0, 2.0, 0.4], trim);
        }
        (LEGS, 0) => {
            // Hakama : pantalon large a plis.
            let cloth = mp(0x4A4466, Pat::Grain);
            k.b([0.0, 12.4, 0.0], [9.0, 1.6, 4.4], trim);
            for sx in [-1.0, 1.0] {
                k.b([sx * 2.4, 8.6, 0.0], [4.4, 6.4, 4.2], cloth);
                k.b([sx * 2.8, 3.0, 0.0], [5.4, 5.2, 4.8], cloth);
            }
            k.b([0.0, 13.4, 2.3], [2.4, 1.0, 0.4], lace);
        }
        (LEGS, _) => {
            // Cuissards haidate : ceinture et deux tabliers de lames.
            k.b([0.0, 12.6, 0.0], [9.4, 1.6, 4.6], lace);
            for sx in [-1.0, 1.0] {
                k.b([sx * 2.5, 7.6, 0.0], [4.4, 8.6, 4.2], plate);
                k.b([sx * 2.5, 3.0, 0.0], [4.6, 0.8, 4.4], trim);
                k.b([sx * 2.5, 1.4, 0.0], [3.4, 2.6, 3.6], m(0x3A3648));
            }
        }
        (_, 0) => {
            // Waraji : sandales de paille tressee, lanieres nouees.
            for sx in [-1.0f32, 1.0] {
                k.b([sx * 2.6, 0.5, 0.0], [3.6, 1.0, 8.0], STRAW);
                k.b([sx * 2.6, 1.3, 2.2], [3.8, 0.6, 0.7], lace);
                k.b([sx * 2.6, 1.3, -0.4], [3.8, 0.6, 0.7], lace);
                k.b([sx * 2.6, 2.2, -2.8], [0.7, 2.6, 0.7], lace);
                k.b([sx * 2.6, 3.4, -1.6], [2.6, 0.6, 3.0], lace);
            }
        }
        _ => {
            // Jambieres suneate : eclisses, genouillere, sandale.
            for sx in [-1.0, 1.0] {
                k.b([sx * 2.7, 5.6, 0.0], [3.6, 8.0, 3.6], plate);
                k.b([sx * 2.7, 10.2, 0.2], [4.0, 1.6, 4.0], trim);
                k.b([sx * 2.7, 2.2, 0.0], [3.9, 0.8, 3.9], lace);
                k.b([sx * 2.7, 0.5, 0.9], [3.8, 1.0, 6.0], m(0x3A3648));
            }
        }
    }
}

/// Modele d'un objet.
/// Le daihachi vu de flanc : plateau a ridelles, deux grandes roues a rayons, brancards.
fn daihachi(k: &mut Kit) {
    k.b([0.0, 6.8, 0.0], [12.0, 0.9, 6.4], HINOKI);
    k.b([-5.7, 8.0, 0.0], [0.6, 1.6, 6.4], WOOD);
    k.b([0.0, 4.4, 0.0], [0.9, 0.9, 9.0], IRON);
    for sz in [-1.0, 1.0] {
        k.b([0.0, 8.0, sz * 2.95], [12.0, 1.6, 0.5], WOOD);
        let z = sz * 4.2;
        let from = k.v.len();
        k.disc([0.0, 4.4, z], 8.8, 0.8, DARKWOOD);
        k.turn(from, [90.0, 0.0, 0.0], [0.0, 4.4, z]);
        k.b([0.0, 4.4, z + sz * 0.45], [7.0, 0.8, 0.3], HINOKI);
        k.b([0.0, 4.4, z + sz * 0.45], [0.8, 7.0, 0.3], HINOKI);
        k.b([0.0, 4.4, z + sz * 0.6], [1.7, 1.7, 0.5], IRON);
        k.b([9.0, 6.8, sz * 2.7], [6.4, 0.8, 0.8], WOOD);
    }
    k.b([12.0, 6.8, 0.0], [0.8, 0.8, 6.2], WOOD);
    k.shift(0, [-3.0, 0.0, 0.0]);
}

/// La fune vue de flanc : coque de cedre, fond sombre, proue effilee qui se releve a droite, etrave, filet
/// vermillon sous le plat-bord, une rame posee en travers.
fn fune(k: &mut Kit, essence: shared::woods::Essence) {
    // Le bambou ne fait pas une fune mais un radeau : cinq tiges liees de deux cordes, une rame posee en travers.
    if essence == shared::woods::TAKE {
        let (cane, deep, node, rope) = (mp(0xCEB854, Pat::Grain), mp(0xB09C42, Pat::Grain), mp(0x806E2C, Pat::Grain), mp(0x7C5C36, Pat::Grain));
        for i in 0..5 {
            let z = -4.0 + i as f32 * 2.0;
            k.b([0.0, 5.0, z], [14.0, 1.7, 1.7], if i % 2 == 0 { cane } else { deep });
            for x in [-3.5 + i as f32 * 0.6, 3.0 - i as f32 * 0.4] {
                k.b([x, 5.0, z], [0.5, 1.9, 1.9], node);
            }
        }
        for x in [-5.0, 5.0] {
            k.b([x, 6.0, 0.0], [0.9, 0.5, 10.4], rope);
        }
        k.r([0.0, 7.2, 0.0], [12.0, 0.6, 0.6], cane, [0.0, 30.0, 0.0]);
        return;
    }
    // Le bois de l'essence : ses planches claires pour la coque, les moyennes pour le tableau arriere, les
    // sombres pour le fond et le plat-bord. La fune de hinoki garde ses couleurs de toujours.
    let (hull, stern, dark) = if essence == shared::woods::HINOKI {
        (HINOKI, WOOD, DARKWOOD)
    } else {
        let [a, b, c, _] = crate::pixels::planks_rgb(essence);
        (mp(c, Pat::Grain), mp(b, Pat::Grain), mp(a, Pat::Grain))
    };
    k.b([-0.6, 5.2, 0.0], [11.6, 3.6, 6.4], hull);
    k.b([-0.6, 3.0, 0.0], [10.4, 1.2, 5.2], dark);
    k.r([6.0, 6.2, 0.0], [3.6, 3.4, 4.4], hull, [0.0, 0.0, 14.0]);
    k.r([8.0, 8.2, 0.0], [1.0, 4.4, 1.2], dark, [0.0, 0.0, -16.0]);
    k.b([-6.6, 5.6, 0.0], [1.0, 4.2, 6.4], stern);
    k.b([-0.6, 7.2, 0.0], [12.0, 0.7, 6.6], dark);
    k.b([-0.6, 6.3, 3.3], [11.6, 0.6, 0.2], RED);
    k.b([-0.6, 6.3, -3.3], [11.6, 0.6, 0.2], RED);
    k.r([-1.0, 8.6, 0.0], [12.0, 0.7, 0.7], hull, [0.0, 0.0, -12.0]);
    k.r([-6.4, 9.6, 0.0], [2.6, 0.5, 1.8], hull, [0.0, 0.0, -12.0]);
}

/// Le hoko : une longue hampe, une ligature a la douille, et un fer large a deux tranchants en feuille.
fn hoko_model(k: &mut Kit, tier: u8) {
    k.b([0.0, 5.6, 0.0], [1.1, 10.4, 1.1], if tier == 0 { HINOKI } else { WOOD });
    k.b([0.0, 0.4, 0.0], [1.5, 0.8, 1.5], DARKWOOD);
    k.b([0.0, 10.4, 0.0], [1.6, 0.9, 1.6], binding(tier));
    k.b([0.0, 11.3, 0.0], [1.3, 0.8, 1.3], spine(tier));
    k.b([0.0, 12.8, 0.0], [2.4, 2.2, 0.6], head(tier));
    k.b([0.0, 13.0, 0.0], [0.5, 3.4, 0.9], spine(tier));
    k.b([0.0, 14.6, 0.0], [1.6, 1.2, 0.5], head(tier));
    k.b([0.0, 15.6, 0.0], [0.7, 0.8, 0.4], head(tier));
}

/// La laque des plaques des gabarits maki-e, d'un motif a l'autre.
pub const MAKIE_PLATES: [u32; 6] = [0x2A2228, 0x3A1E22, 0x1E2A34, 0x23302A, 0x34283A, 0x3A3020];

pub fn design(id: Id) -> Kit {
    let mut kit = Kit::default();
    let k = &mut kit;
    if let Some((slot, tier)) = armor(id).filter(|a| a.1 != shared::items::KAPPA_TIER) {
        armor_model(k, slot, tier);
        return kit;
    }
    if let Some((kind, tier)) = tool(id) {
        tool_model(k, kind, tier);
        return kit;
    }
    if let Some(tier) = hoko(id) {
        hoko_model(k, tier);
        return kit;
    }
    if let Some(c) = shared::momen::harness_color(id) {
        // Un furoshiki : une etoffe carree de sa couleur, pliee en ballot, ses deux coins noues en oreilles sur le
        // dessus, une poignee de cuir et une paire de lunettes de vol posees devant.
        let base = shared::dyes::RGB[c as usize];
        let shade = {
            let f = |v: u32| ((v as f32) * 0.76) as u32;
            (f(base >> 16 & 255) << 16) | (f(base >> 8 & 255) << 8) | f(base & 255)
        };
        k.b([0.0, 3.6, 0.0], [13.0, 6.4, 11.0], ma(base, shade, Pat::Dots));
        k.b([0.0, 6.9, 0.0], [11.0, 0.6, 9.0], m(shade));
        k.r([-2.2, 8.4, 0.0], [3.2, 2.6, 2.4], m(base), [0.0, 0.0, 30.0]);
        k.r([2.2, 8.4, 0.0], [3.2, 2.6, 2.4], m(base), [0.0, 0.0, -30.0]);
        k.b([0.0, 7.6, 0.0], [2.2, 1.8, 2.2], m(shade));
        k.b([0.0, 3.0, 5.6], [12.0, 0.8, 0.4], m(0x5C3620));
        for x in [-3.0, 3.0] {
            k.b([x, 3.0, 5.8], [4.0, 3.4, 0.6], m(0x78482A));
            k.b([x, 3.0, 6.1], [2.8, 2.4, 0.3], m(0xC4E2EE));
        }
        return kit;
    }
    if shared::ema::kind_of(id).is_some() {
        // Un ema d'invocation : une plaque de bois clair a toit pointu, sa cordelette vermillon, ses motifs peints.
        let (wood, roof, cord, paint) = (ma(0xE8D8B8, 0xD8C4A0, Pat::Grain), m(0xB89868), m(0xC0392B), m(0x5A4A3A));
        k.b([0.0, 6.0, 0.0], [10.0, 7.0, 1.2], wood);
        k.r([-2.6, 10.6, 0.0], [6.2, 1.4, 1.6], roof, [0.0, 0.0, 28.0]);
        k.r([2.6, 10.6, 0.0], [6.2, 1.4, 1.6], roof, [0.0, 0.0, -28.0]);
        k.b([0.0, 13.0, 0.0], [0.8, 2.4, 0.8], cord);
        k.b([0.0, 6.4, 0.7], [5.0, 3.6, 0.3], paint);
        return kit;
    }
    if let Some(p) = shared::makie::pattern_of(id) {
        // Un gabarit maki-e : une plaque de laque bordee de vermillon, son motif en relief d'or.
        let (plate, rim, gold) = (ma(MAKIE_PLATES[p % MAKIE_PLATES.len()], 0x18141A, Pat::Speck), m(0xC0392B), m(0xE8B83A));
        k.b([0.0, 1.0, 0.0], [11.0, 1.6, 11.0], plate);
        for z in [-5.3, 5.3] {
            k.b([0.0, 1.9, z], [11.2, 0.4, 0.6], rim);
        }
        for x in [-5.3, 5.3] {
            k.b([x, 1.9, 0.0], [0.6, 0.4, 11.2], rim);
        }
        for r in shared::makie::MOTIFS[p] {
            k.b([r[0] * 4.8, 2.1, -r[1] * 4.8], [(r[2] * 9.6).max(1.2), 0.6, (r[3] * 9.6).max(1.2)], gold);
        }
        return kit;
    }
    match id {
        STICK => {
            k.seg([0.0, 0.0], [0.0, 15.0], 1.5, 1.5, WOOD);
            k.seg([0.3, 8.6], [2.6, 11.0], 0.9, 0.9, WOOD);
            k.b([0.0, 15.2, 0.0], [1.2, 0.6, 1.2], m(0xE0C090));
            k.b([0.0, 4.6, 0.0], [1.7, 0.6, 1.7], DARKWOOD);
        }
        COAL | CHARCOAL => {
            let c = if id == CHARCOAL { ma(0x2E2620, 0x5E4A3A, Pat::Bands) } else { ma(0x33363E, 0x70788A, Pat::Dots) };
            k.r([0.0, 3.0, 0.0], [7.0, 5.0, 6.0], c, [0.0, 20.0, 8.0]);
            k.r([-2.5, 5.6, 1.0], [4.0, 3.6, 4.0], c, [10.0, -15.0, -12.0]);
            k.r([2.6, 5.2, -0.6], [3.6, 3.0, 3.4], c, [0.0, 30.0, 15.0]);
            k.r([1.0, 1.6, 2.8], [3.0, 2.4, 2.4], c, [0.0, -30.0, 0.0]);
        }
        IRON_INGOT => ingot(k, mp(0xCDD3DC, Pat::Metal), mp(0x8E96A6, Pat::Plain)),
        GOLD_INGOT => ingot(k, GOLD, m(0xB07C1E)),
        COPPER_INGOT => ingot(k, mp(0xE07A4E, Pat::Metal), m(0x9A4A2A)),
        RAW_IRON => raw_ore(k, ma(0x9C8270, 0x7A6252, Pat::Speck), mp(0xE2BFA0, Pat::Metal)),
        RAW_GOLD => raw_ore(k, ma(0xB8902E, 0x8A6A1E, Pat::Speck), mp(0xFFD95A, Pat::Metal)),
        RAW_COPPER => raw_ore(k, ma(0x9A5A3E, 0x6E3E2A, Pat::Speck), ma(0xE88A5A, 0x5FB898, Pat::Dots)),
        IRON_NUGGET => nuggets(k, STEEL),
        GOLD_NUGGET => nuggets(k, GOLD),
        COPPER_NUGGET => nuggets(k, mp(0xE07A4E, Pat::Metal)),
        // Le gunjo : des morceaux d'outremer, mouchetes d'or comme le lapis-lazuli.
        GUNJO => nuggets(k, ma(0x2A4DB5, 0xE8C860, Pat::Dots)),
        NENDO_BALL => {
            // Une boule d'argile humide, petrie a la main : un peu aplatie, marquee de traces de doigts.
            let clay = ma(0xA1A6B3, 0x868C9C, Pat::Dots);
            k.b([0.0, 4.6, 0.0], [7.4, 6.4, 7.0], clay);
            k.b([0.0, 4.6, 0.0], [8.6, 4.6, 5.6], clay);
            k.b([0.0, 4.6, 0.0], [5.6, 7.6, 5.4], clay);
        }
        TAMAHAGANE => ingot(k, ma(0x4C62A0, 0x8FA3D8, Pat::Bands), m(0xE8B93A)),
        DIAMOND => {
            // Pierre taillee : culasse en pointe, rondiste, couronne et table.
            let d = mp(0x5FDDD8, Pat::Metal);
            for (y, w) in [(0.6, 1.4), (1.8, 3.0), (3.0, 4.6), (4.2, 6.2), (5.4, 7.8)] {
                k.disc([0.0, y, 0.0], w, 1.22, d);
            }
            k.disc([0.0, 6.5, 0.0], 9.2, 1.0, mp(0x8FEEE8, Pat::Metal));
            k.disc([0.0, 7.4, 0.0], 7.6, 0.9, d);
            k.disc([0.0, 8.1, 0.0], 5.6, 0.6, m(0xC8FAF4));
        }
        VOLT_DUST => powder(k, ma(0x9A6AE8, 0xE0D0FF, Pat::Dots)),
        SPORE => powder(k, ma(0xF2D070, 0xFFF6D0, Pat::Dots)),
        FERTILIZER => powder(k, ma(0x8A6A4A, 0xEDE6D2, Pat::Dots)),
        DRIED_TEA => powder(k, ma(0x3E5A30, 0x6E8A4A, Pat::Dots)),
        SEEDS => {
            // Mesure de riz (masu) : une boite carree en hinoki, pleine de grains.
            k.b([0.0, 0.5, 0.0], [8.0, 1.0, 8.0], HINOKI);
            k.ring([0.0, 3.0, 0.0], 8.6, 5.0, 0.9, HINOKI);
            k.b([0.0, 4.9, 0.0], [6.8, 0.8, 6.8], RICE);
            k.b([0.0, 5.6, 0.0], [4.6, 0.8, 4.6], RICE);
            k.b([0.3, 6.2, -0.2], [2.4, 0.6, 2.4], RICE);
        }
        SOY_BEANS => grains(k, [1.7, 1.4, 1.5], mp(0xE2C98A, Pat::Plain)),
        KABOCHA_SEEDS => grains(k, [2.2, 0.6, 1.4], m(0xF2E8C8)),
        WHEAT_ITEM => {
            for i in -2i32..=2 {
                let f = i as f32;
                k.seg([f * 0.5, 0.4], [f * 1.9, 10.6], 0.7, 0.7, STRAW);
                k.seg([f * 1.9, 10.2], [f * 2.7 + 0.5, 14.8], 1.4, 1.2, ma(0xE8C24A, 0xFFF0A8, Pat::Dots));
            }
            k.b([0.0, 4.4, 0.0], [5.2, 1.1, 1.5], RED);
            k.b([1.6, 3.6, 0.6], [0.8, 2.0, 0.5], RED);
        }
        BREAD => {
            for (y, h, w, d) in [(1.25, 2.5, 9.0, 4.0), (3.5, 2.0, 7.2, 4.0), (5.4, 1.8, 5.2, 4.0), (7.0, 1.4, 3.2, 3.8), (8.0, 0.8, 1.6, 3.4)] {
                k.b([0.0, y, 0.0], [w, h, d], RICE);
            }
            k.b([0.0, 1.9, 0.0], [4.2, 3.8, 4.5], SEAWEED);
        }
        CARROT_ITEM => {
            let w = ma(0xF4F0E4, 0xD8D2C4, Pat::Bands);
            for (y, h, d) in [(9.6, 3.0, 3.4), (6.6, 3.0, 3.0), (3.9, 2.6, 2.3), (1.9, 1.6, 1.4), (0.6, 1.0, 0.7)] {
                k.b([0.0, y, 0.0], [d, h, d], w);
            }
            k.b([0.0, 11.3, 0.0], [2.3, 0.7, 2.3], m(0xB8D488));
            k.seg([0.0, 11.4], [-2.6, 15.6], 1.3, 0.6, LEAF);
            k.seg([0.0, 11.4], [0.3, 16.2], 1.3, 0.6, LEAF);
            k.seg([0.0, 11.4], [2.8, 15.2], 1.3, 0.6, LEAF);
        }
        RAW_MEAT => meat(k, ma(0xD85A66, 0xF6C0C4, Pat::Dots), m(0xF6E8DC)),
        COOKED_MEAT => meat(k, ma(0xA8643A, 0x5E3420, Pat::Bands), m(0xE0B880)),
        RAW_MUTTON => meat(k, ma(0xE07A80, 0xF8D8D6, Pat::Dots), m(0xFBF1E6)),
        COOKED_MUTTON => meat(k, ma(0x9A5A34, 0x6A3A22, Pat::Bands), m(0xD8B07A)),
        ROTTEN => meat(k, ma(0x8E2A4A, 0x7AB84A, Pat::Dots), m(0xB89AC0)),
        RAW_USAGI => haunch(k, ma(0xE07A80, 0xF8C8CC, Pat::Dots), m(0xF6E8DC)),
        COOKED_USAGI => haunch(k, ma(0xB8743E, 0x6E3E1E, Pat::Bands), m(0xE8C088)),
        USAGI_HIDE => {
            // Une peau souple, poil gris-brun, les pattes ecartees.
            let fur = mp(0xB8A088, Pat::Speck);
            k.b([0.0, 8.0, 0.0], [6.0, 7.0, 0.6], fur);
            for (x, y) in [(-4.0, 12.4), (4.0, 12.4), (-4.0, 3.6), (4.0, 3.6)] {
                k.b([x, y, 0.0], [2.0, 1.8, 0.6], fur);
            }
            k.b([0.0, 14.6, 0.0], [2.2, 1.4, 0.6], fur);
            k.b([0.0, 8.0, 0.15], [3.6, 4.6, 0.6], m(0xE6D6C2));
        }
        UMIGAME_UROKO => {
            // L'ecaille d'umigame : une plaque verte bombee, cerclee de vert sombre, striee de clair.
            k.b([0.0, 8.0, 0.0], [7.0, 8.0, 0.8], m(0x2E6A3A));
            k.b([0.0, 8.0, 0.3], [5.6, 6.6, 0.8], ma(0x5A9A4A, 0x8ABE6A, Pat::Bands));
            k.b([0.0, 8.0, 0.6], [2.4, 3.0, 0.6], m(0x9ACA7A));
        }
        OKAMI_YOROI => {
            // L'armure d'okami : un dossard de plaques ocre en bandes, deux flancs, un plastron.
            let plate = ma(0xCEA06C, 0xE0BC88, Pat::Bands);
            k.b([0.0, 9.0, 0.0], [6.5, 4.0, 0.8], plate);
            k.b([-6.0, 6.0, 0.0], [1.4, 3.6, 0.8], plate);
            k.b([6.0, 6.0, 0.0], [1.4, 3.6, 0.8], plate);
            k.b([0.0, 13.6, 0.0], [4.0, 1.6, 0.8], m(0x8C603E));
            for x in [-3.0, 0.0, 3.0] {
                k.b([x, 9.0, 0.5], [0.5, 4.0, 0.5], m(0x8C603E));
            }
        }
        SENZANKO_UROKO => {
            // L'ecaille de senzankō : une plaque ocre en ecu, bordee de brun, une arete claire au milieu.
            k.b([0.0, 8.0, 0.0], [6.0, 7.0, 0.8], m(0x8C603E));
            k.b([0.0, 8.6, 0.3], [4.8, 5.6, 0.8], ma(0xC4966A, 0xD8B080, Pat::Bands));
            k.b([0.0, 3.0, 0.2], [3.0, 1.6, 0.7], m(0x8C603E));
            k.b([0.0, 9.0, 0.6], [0.8, 4.0, 0.5], m(0xE8CCA0));
        }
        LEATHER => {
            let l = mp(0xA8643A, Pat::Speck);
            k.b([0.0, 8.0, 0.0], [9.0, 10.0, 0.7], l);
            for (x, y) in [(-5.2, 12.6), (5.2, 12.6), (-5.2, 3.4), (5.2, 3.4)] {
                k.b([x, y, 0.0], [2.6, 2.6, 0.7], l);
            }
            k.b([0.0, 13.7, 0.0], [3.0, 1.6, 0.7], l);
            k.b([0.0, 2.4, 0.0], [1.6, 1.6, 0.7], l);
            k.b([0.0, 8.0, 0.2], [0.6, 8.0, 0.6], m(0x7A4628));
        }
        FEATHER => {
            let v = ma(0xF4F4F0, 0xC4CDE2, Pat::Grain);
            k.seg([0.0, 0.0], [0.0, 15.6], 0.5, 0.6, m(0xE8DCC0));
            k.seg([0.0, 4.6], [0.0, 13.6], 3.6, 0.3, v);
            k.seg([0.0, 13.2], [0.0, 15.4], 2.2, 0.3, v);
            k.seg([0.0, 2.6], [0.0, 4.8], 2.4, 0.3, mp(0xC4CDE2, Pat::Grain));
            k.b([0.0, 14.6, 0.05], [1.2, 1.4, 0.35], m(0x56607A));
        }
        EGG | AO_TAMAGO | CHA_TAMAGO => {
            let e = mp(match id { AO_TAMAGO => 0xA8D0E6, CHA_TAMAGO => 0xC4905E, _ => 0xF2EAD8 }, Pat::Speck);
            for (y, h, w) in [(0.6, 1.2, 3.0), (2.2, 2.2, 4.8), (4.3, 2.2, 5.2), (6.2, 1.8, 4.4), (7.6, 1.2, 2.8)] {
                k.disc([0.0, y, 0.0], w * 1.15, h, e);
            }
        }
        STRING => {
            // Corde sacree : torsade de paille, pompons et papiers plies en eclair.
            k.b([0.0, 11.0, 0.0], [13.6, 2.2, 2.2], STRAW);
            k.b([0.0, 10.9, 0.0], [7.0, 3.0, 3.0], STRAW);
            for x in [-4.6, 0.0, 4.6] {
                k.b([x, 7.8, 0.0], [1.2, 4.4, 1.2], mp(0xDDBD6C, Pat::Grain));
                k.b([x, 5.2, 0.0], [1.8, 1.4, 1.8], mp(0xDDBD6C, Pat::Grain));
            }
            for x in [-2.3, 2.3] {
                k.b([x, 8.6, 0.4], [1.3, 2.2, 0.3], WHITE);
                k.b([x + 0.7, 6.5, 0.4], [1.3, 2.2, 0.3], WHITE);
                k.b([x, 4.4, 0.4], [1.3, 2.2, 0.3], WHITE);
            }
        }
        BONE => {
            k.seg([0.0, 1.6], [0.0, 14.4], 1.4, 1.4, IVORY);
            for y in [1.0, 15.0] {
                k.b([-0.8, y, 0.0], [1.7, 1.9, 1.7], IVORY);
                k.b([0.8, y, 0.0], [1.7, 1.9, 1.7], IVORY);
            }
        }
        PEARL => {
            // Perle d'esprit, coiffee de sa flammeche.
            k.ball([0.0, 4.2, 0.0], 4.2, mp(0x8FA3D8, Pat::Glow));
            k.b([0.0, 9.2, 0.0], [2.2, 1.8, 2.2], m(0xC8D8FF));
            k.b([0.6, 10.7, 0.0], [1.3, 1.5, 1.3], m(0xE4ECFF));
            k.b([1.1, 11.9, 0.0], [0.7, 1.1, 0.7], WHITE);
        }
        WYRM_HEART => {
            // Perle du dragon dans sa griffe d'or.
            k.b([0.0, 0.5, 0.0], [5.0, 1.0, 5.0], GOLD);
            k.ball([0.0, 5.6, 0.0], 4.4, mp(0x3FD0C8, Pat::Glow));
            for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                k.r([sx * 3.3, 2.8, sz * 3.3], [1.1, 4.6, 1.1], GOLD, [sz * 14.0, 0.0, -sx * 14.0]);
                k.b([sx * 3.2, 5.4, sz * 3.2], [0.9, 1.2, 0.9], GOLD);
            }
        }
        EMBER_CRYSTAL => crystals(k, mp(0xF08A24, Pat::Glow), mp(0x4A2E2E, Pat::Speck)),
        HONOO_BO => {
            // G47 : le baton de braise, rougeoyant, sa pointe plus claire.
            k.seg([0.0, 0.0], [0.0, 15.0], 1.6, 1.6, mp(0xE8701E, Pat::Glow));
            k.b([0.0, 15.2, 0.0], [1.4, 0.6, 1.4], mp(0xFFD95A, Pat::Glow));
            k.b([0.0, 5.0, 0.0], [1.9, 0.6, 1.9], m(0xB8320E));
        }
        HONOO_KONA => powder(k, ma(0xF0A02A, 0xFFE07A, Pat::Dots)),
        // L'eclat de sekiei : un cristal laiteux sur un caillou de roche de Yomi.
        shared::yomi::SEKIEI => crystals(k, mp(0xEEE8E2, Pat::Speck), mp(0x5A2A2E, Pat::Speck)),
        // L'Œil de Ryūjin : une bille d'ambre qui luit, sa pupille fendue d'encre, un reflet clair.
        shared::jingu::RYUJIN_ME => {
            k.ball([0.0, 4.4, 0.0], 4.4, mp(0xECA828, Pat::Glow));
            k.b([0.0, 4.4, 4.1], [1.0, 5.2, 0.8], INK);
            k.b([-1.8, 6.2, 3.6], [1.0, 1.0, 0.6], m(0xFFF4D0));
        }
        // La clé du dōjō : une clé de laiton a l'anneau rond, deux dents, un gland rouge ; la clé maudite, de laque
        // noire, ses dents d'or, son gland violet.
        shared::shiren::KAGI | shared::shiren::KAGI_MAGA => {
            let ominous = id == shared::shiren::KAGI_MAGA;
            let metal = if ominous { mp(0x1E1A24, Pat::Speck) } else { mp(0xC89A3C, Pat::Speck) };
            let teeth = if ominous { GOLD } else { metal };
            let tassel = if ominous { m(0x6A2A8A) } else { m(0xC8302A) };
            k.b([0.0, 12.4, 0.0], [5.0, 1.2, 1.2], metal);
            k.b([0.0, 6.6, 0.0], [5.0, 1.2, 1.2], metal);
            k.b([-2.0, 9.5, 0.0], [1.2, 5.0, 1.2], metal);
            k.b([2.0, 9.5, 0.0], [1.2, 5.0, 1.2], metal);
            k.b([0.0, 1.6, 0.0], [1.3, 9.0, 1.3], metal);
            k.b([1.6, -1.2, 0.0], [2.0, 1.1, 1.0], teeth);
            k.b([1.4, 0.8, 0.0], [1.6, 1.1, 1.0], teeth);
            k.b([0.0, 14.0, 0.0], [0.8, 1.6, 0.8], tassel);
            k.b([0.0, 15.4, 0.0], [2.2, 1.6, 2.2], tassel);
        }
        BUCKET => pail(k, None),
        WATER_BUCKET => pail(k, Some(ma(0x3F86D6, 0xA8D4FF, Pat::Dots))),
        LAVA_BUCKET => pail(k, Some(ma(0xF08A24, 0xFFE070, Pat::Dots))),
        MILK_BUCKET => pail(k, Some(ma(0xFAF8F2, 0xE8E2D6, Pat::Dots))),
        // Le seau de konayuki : de la neige poudreuse, blanche et bleutee.
        shared::kori::KONAYUKI_BUCKET => pail(k, Some(ma(0xEEF4FA, 0xC8DCEC, Pat::Speck))),
        HORAGAI => {
            // La conque des yamabushi : sa coquille rayee, sa pointe, l'embouchure de laiton et son cordon rouge.
            let shell = ma(0xF2E2C8, 0xC88A5A, Pat::Bands);
            k.b([0.0, 7.0, 0.0], [4.6, 5.4, 3.2], shell);
            k.b([0.0, 12.6, 0.0], [3.0, 2.2, 2.4], shell);
            k.b([0.0, 15.0, 0.0], [1.4, 1.2, 1.2], m(0xE8D2B0));
            k.b([-4.2, 7.6, 0.0], [0.8, 3.4, 2.6], m(0xF4C2AC));
            k.b([0.0, 1.0, 0.0], [1.8, 1.2, 1.8], m(0xC8A040));
            k.b([3.6, 4.0, 0.6], [0.6, 3.0, 0.6], m(0xC23A3A));
            k.turn(0, [0.0, 0.0, -20.0], [0.0, 8.0, 0.0]);
        }
        LIGHTER => {
            // Briquet a silex : la lame d'acier dans sa poignee de bois, et la pierre.
            k.b([-1.6, 9.4, 0.0], [8.6, 3.0, 1.5], DARKWOOD);
            k.b([-1.6, 11.2, 0.0], [5.6, 0.9, 1.3], DARKWOOD);
            k.b([-1.6, 7.4, 0.0], [9.6, 1.1, 1.0], STEEL);
            k.b([-1.6, 12.0, 0.0], [1.4, 1.2, 0.7], RED);
            k.r([3.6, 3.4, 0.0], [4.2, 3.2, 2.4], mp(0x4A4E5A, Pat::Metal), [0.0, 20.0, 24.0]);
            k.r([2.2, 2.2, 0.6], [2.4, 2.0, 1.8], mp(0x4A4E5A, Pat::Metal), [0.0, -10.0, -20.0]);
            for (x, y) in [(0.4, 5.6), (1.8, 6.2), (-0.8, 4.6)] {
                k.b([x, y, 0.4], [0.6, 0.6, 0.6], m(0xFFD95A));
            }
        }
        APPLE => {
            fruit(k, mp(0xD03A30, Pat::Glow), 4.2);
            k.r([2.2, 9.4, 0.0], [2.8, 0.5, 1.7], LEAF, [0.0, 0.0, 22.0]);
        }
        KAMA_E => {
            // Le manche de kama du kamaitachi : un bois blanchi par le vent, lie de bandes bleu pale, la virole d'acier
            // ou tenait la lame.
            k.b([0.0, 7.5, 0.0], [1.6, 14.0, 1.6], ma(0xD8CCB0, 0x9CB8C8, Pat::Bands));
            k.b([0.0, 14.8, 0.0], [2.4, 1.6, 2.4], STEEL);
            k.b([0.0, 1.0, 0.0], [2.2, 1.4, 2.2], m(0x7AA8C0));
            for y in [4.0, 9.0] {
                k.b([0.0, y, 0.0], [2.0, 0.8, 2.0], m(0xA8D4E8));
            }
            k.turn(0, [0.0, 0.0, -35.0], [0.0, 8.0, 0.0]);
        }
        KAZEDAMA => {
            // Le kazedama : une boule de vent pale, ceinte de deux tourbillons.
            k.ball([0.0, 6.5, 0.0], 4.2, mp(0xCDEBF4, Pat::Glow));
            k.r([0.0, 6.5, 0.0], [10.0, 1.2, 10.0], ma(0xF4FBFF, 0x8CC4DC, Pat::Bands), [0.0, 0.0, 20.0]);
            k.r([0.0, 6.5, 0.0], [9.0, 1.0, 9.0], m(0xA8D8EC), [25.0, 0.0, -15.0]);
        }
        RYUGU_KAKERA => {
            // L'eclat de Ryugu : une lame de pierre vert d'eau, veinee de turquoise, cassee en biais.
            k.r([0.0, 6.0, 0.0], [3.2, 11.0, 1.4], mp(0x5FA89A, Pat::Bands), [0.0, 0.0, -28.0]);
            k.r([-0.6, 6.4, 0.6], [1.2, 7.0, 0.6], m(0x9CE0D0), [0.0, 0.0, -28.0]);
            k.r([1.6, 2.6, 0.0], [2.0, 3.0, 1.2], m(0x3E7E74), [0.0, 0.0, 15.0]);
        }
        RYUGU_TAMA => {
            // Les perles de Ryugu : trois perles qui luisent d'un blanc bleute, la plus grosse au milieu.
            k.ball([0.0, 6.5, 0.0], 3.2, mp(0xE4F6F2, Pat::Glow));
            k.ball([-3.4, 3.6, 0.0], 2.0, mp(0xBDEBE4, Pat::Glow));
            k.ball([3.2, 3.2, 0.0], 1.8, mp(0xD2F2EC, Pat::Glow));
        }
        KIN_RINGO => {
            // La pomme doree : de l'or poli, une feuille d'or plus pale.
            fruit(k, mp(0xF2C440, Pat::Glow), 4.2);
            k.r([2.2, 9.4, 0.0], [2.8, 0.5, 1.7], m(0xE8D27A), [0.0, 0.0, 22.0]);
        }
        KIN_RINGO_KAMI => {
            // La pomme doree benie : un or plus vif, ceinte d'une corde sacree rouge et blanche, un shide de papier.
            fruit(k, mp(0xFFD84A, Pat::Glow), 4.2);
            k.r([2.2, 9.4, 0.0], [2.8, 0.5, 1.7], m(0xFFF0A8), [0.0, 0.0, 22.0]);
            k.b([0.0, 4.4, 0.0], [8.8, 0.7, 8.8], ma(0xF4F0E4, 0xC8302C, Pat::Bands));
            k.b([2.6, 2.6, 4.4], [1.2, 2.4, 0.3], m(0xFAF8F0));
            k.b([2.6, 0.9, 4.4], [1.2, 1.4, 0.3], m(0xFAF8F0));
        }
        PEACH => {
            let p = mp(0xF7A8A0, Pat::Glow);
            k.ball([0.0, 4.6, 0.0], 4.4, p);
            k.b([0.0, 9.0, 0.0], [1.8, 1.0, 1.8], p);
            k.b([0.0, 4.8, 0.0], [0.6, 8.6, 9.0], m(0xE0786E));
            for sx in [-1.0, 1.0] {
                k.r([sx * 3.4, 0.5, 1.2], [4.2, 0.6, 2.4], LEAF, [0.0, sx * 24.0, sx * 12.0]);
            }
        }
        FLINT => shards(k, mp(0x4A4E5A, Pat::Metal)),
        TAMA_SHARD => shards(k, mp(0x5C74B4, Pat::Metal)),
        ARROW => {
            k.b([0.0, 7.4, 0.0], [0.7, 12.4, 0.7], ma(0xD8C48A, 0x8A7A44, Pat::Bands));
            k.b([0.0, 14.2, 0.0], [1.6, 1.6, 0.5], STEEL);
            k.b([0.0, 15.4, 0.0], [0.9, 1.0, 0.45], STEEL);
            k.b([0.0, 13.2, 0.0], [1.0, 0.6, 1.0], RED);
            let f = ma(0xF4F4F0, 0x56607A, Pat::Bands);
            k.b([0.0, 3.4, 0.0], [2.6, 3.6, 0.3], f);
            k.b([0.0, 3.4, 0.0], [0.3, 3.6, 2.6], f);
            k.b([0.0, 1.2, 0.0], [0.9, 0.6, 0.9], RED);
        }
        CART => daihachi(k),
        shared::meirei::GURUMA => {
            // G17 : le meirei-guruma, le daihachi et son meirei-ban laque orange, sceau dore et fleche noire.
            daihachi(k);
            k.b([-3.0, 11.8, 0.0], [6.2, 5.8, 5.6], mp(0xD8742C, Pat::Metal));
            k.b([-3.0, 11.8, 2.85], [3.4, 3.4, 0.3], GOLD);
            k.b([-3.0, 11.8, 3.0], [1.6, 1.6, 0.2], INK);
        }
        shared::meirei::SHIRABE_BO => {
            // G17 : le shirabe-bo, une baguette laquee sombre, sa pointe de jade et son cordon vermillon.
            k.seg([0.0, 0.0], [0.0, 14.0], 1.4, 1.2, DARKWOOD);
            k.b([0.0, 14.8, 0.0], [2.2, 2.2, 2.2], mp(0x5CC8A0, Pat::Metal));
            k.b([0.0, 13.4, 0.0], [1.7, 0.6, 1.7], GOLD);
            k.b([0.0, 3.6, 0.0], [1.7, 1.2, 1.7], RED);
        }
        CHEST_CART => {
            // Le daihachi et sa malle laquee a ferrure doree.
            daihachi(k);
            k.b([-3.0, 11.6, 0.0], [6.4, 5.4, 5.6], DARKWOOD);
            k.b([-3.0, 13.0, 0.0], [6.6, 0.6, 5.8], LACQUER);
            k.b([-3.0, 12.4, 2.85], [1.2, 1.6, 0.3], GOLD);
        }
        HOPPER_CART => {
            // Le daihachi et son entonnoir de fer : la cuve en haut, le bec dessous.
            daihachi(k);
            k.b([-3.0, 13.0, 0.0], [6.6, 2.6, 5.6], IRON);
            k.b([-3.0, 13.9, 0.0], [5.0, 0.8, 4.0], BLACK);
            k.b([-3.0, 10.4, 0.0], [3.4, 2.6, 3.0], IRON);
        }
        TNT_CART => {
            // Le daihachi et son tonnelet de poudre : rouge, ceint de papier, meche noire.
            daihachi(k);
            k.b([-3.0, 11.8, 0.0], [6.0, 5.8, 5.4], RED);
            k.b([-3.0, 11.8, 0.0], [6.2, 1.6, 5.6], PAPER);
            k.b([-3.0, 15.2, 0.0], [0.5, 1.2, 0.5], INK);
        }
        FURNACE_CART => {
            // Le kikansha : le daihachi et son four de pierre, gueule sombre, cheminee.
            daihachi(k);
            let stone = mp(0x8A8A90, Pat::Speck);
            k.b([-3.0, 11.8, 0.0], [6.4, 5.8, 5.6], stone);
            k.b([-3.0, 11.0, 2.85], [3.0, 2.2, 0.3], INK);
            k.b([-5.0, 15.6, 0.0], [1.6, 2.2, 1.6], IRON);
        }
        HAGOROMO => {
            let silk = ma(0xF6EEF8, 0xF0B8D0, Pat::Dots);
            let trim = ma(0xFFFFFF, 0xA8D4FF, Pat::Dots);
            k.b([0.0, 6.6, 0.0], [6.4, 11.0, 1.2], silk);
            k.b([0.0, 10.6, 0.0], [14.6, 4.4, 1.0], silk);
            for sx in [-1.0, 1.0] {
                k.b([sx * 6.1, 7.4, 0.0], [2.4, 2.4, 1.0], silk);
                k.b([sx * 7.6, 10.6, 0.0], [0.9, 4.8, 1.3], trim);
                k.segz([sx * 1.9, 12.9], [0.0, 8.4], 0.4, 0.9, 0.9, GOLD);
            }
            k.b([0.0, 6.6, 0.0], [6.8, 1.8, 1.6], m(0xD070A0));
            k.b([0.0, 6.6, 0.6], [1.4, 1.2, 0.6], GOLD);
            k.b([0.0, 1.2, 0.0], [7.4, 1.5, 1.5], trim);
        }
        TOKKURI | POTION | SPLASH_POTION | LINGERING_POTION | RYUJIN_BREATH => {
            // Le tokkuri : panse ronde de ceramique, col etroit, bord bleu ; plein, son remede se voit au col.
            let glaze = ma(0xEDE6D8, 0xC9BFAE, Pat::Bands);
            let liquid = match id {
                TOKKURI => m(0xEDE6D8),
                RYUJIN_BREATH => m(0xC060D0),
                _ => m(0xE0E0E8),
            };
            let wide = if id == SPLASH_POTION || id == LINGERING_POTION { 1.2 } else { 1.0 };
            k.b([0.0, 4.6, 0.0], [8.0 * wide, 7.6, 4.0], glaze);
            k.b([0.0, 9.6, 0.0], [4.6, 2.6, 3.0], glaze);
            k.b([0.0, 12.6, 0.0], [2.6, 3.6, 2.2], liquid);
            k.b([0.0, 14.8, 0.0], [3.4, 0.9, 2.6], m(0x3A5A8A));
            k.b([0.0, 4.6, 2.05], [5.0, 4.0, 0.2], liquid);
            if id == SPLASH_POTION {
                // La fiole eclatante porte un cordon de spores rouges.
                k.b([0.0, 8.6, 0.0], [6.4, 0.8, 3.6], m(0xC83A3A));
            }
            if id == LINGERING_POTION || id == RYUJIN_BREATH {
                // Une brume s'echappe du col.
                for (x, y) in [(-1.4, 15.8), (1.2, 15.4)] {
                    k.b([x, y, 0.0], [1.4, 0.6, 1.4], m(0xD8D0F0));
                }
            }
        }
        HOTARU_YA => {
            // La hotaru-ya : une hampe poudree d'or, sa pointe qui luit comme une luciole.
            k.b([0.0, 7.4, 0.0], [0.7, 12.4, 0.7], ma(0xE8D47A, 0xA08A3A, Pat::Speck));
            k.b([0.0, 14.2, 0.0], [1.6, 1.6, 0.5], m(0xF4E66A));
            k.b([0.0, 15.4, 0.0], [0.9, 1.0, 0.45], m(0xFFF6B0));
            let f = ma(0xF8F0C8, 0xC8A848, Pat::Bands);
            k.b([0.0, 3.4, 0.0], [2.6, 3.6, 0.3], f);
            k.b([0.0, 3.4, 0.0], [0.3, 3.6, 2.6], f);
        }
        AYASHI_JIRU => {
            // L'ayashii-jiru : le bol laque, un bouillon trouble, des lamelles de champignon et une fleur qui y flotte.
            let y = bowl(k, m(0x5E3A26), m(0x2C2A36));
            k.disc([0.0, y, 0.0], 8.8, 0.6, ma(0x6E5A48, 0x8A6A7A, Pat::Dots));
            k.b([-1.6, y + 0.5, -0.8], [2.0, 0.7, 1.4], m(0x9A6238));
            k.b([1.6, y + 0.5, 1.4], [1.8, 0.6, 1.2], m(0xD8322A));
            for (x, z) in [(0.6, -1.4), (-0.4, -0.4), (1.4, -0.6), (0.2, -2.2)] {
                k.b([x, y + 0.6, z], [1.0, 0.5, 1.0], m(0xE8B8E0));
            }
            k.b([0.7, y + 0.8, -1.2], [0.6, 0.5, 0.6], m(0xF4E05A));
        }
        NAFUDA => {
            // La nafuda : une plaquette de washi bordee de bois, percee d'un oeillet ou passe sa cordelette.
            k.b([0.0, 6.0, 0.0], [7.0, 9.0, 0.8], ma(0xF2E8D2, 0xD8CCB0, Pat::Bands));
            k.b([0.0, 1.2, 0.0], [7.0, 0.8, 1.0], m(0x8A5A34));
            k.b([-3.3, 6.0, 0.0], [0.6, 9.4, 1.0], m(0x8A5A34));
            k.b([3.3, 6.0, 0.0], [0.6, 9.4, 1.0], m(0x8A5A34));
            k.b([0.0, 10.8, 0.0], [5.0, 1.0, 1.0], m(0x8A5A34));
            k.b([0.0, 12.2, 0.0], [1.6, 1.6, 1.0], m(0xC8A24A));
            k.b([-1.2, 14.0, 0.0], [0.6, 2.6, 0.6], m(0xC83A3A));
            k.b([1.2, 14.0, 0.0], [0.6, 2.6, 0.6], m(0xC83A3A));
            k.b([0.0, 15.2, 0.0], [3.0, 0.6, 0.6], m(0xC83A3A));
            for y in [4.4, 6.2, 8.0] {
                k.b([0.0, y, 0.45], [4.0, 0.4, 0.1], m(0x3A3440));
            }
        }
        id if shared::zabuton::is(id) => {
            // Le zabuton : un coussin carre et rebondi de sa couleur, pique au milieu, quatre glands aux coins.
            let base = shared::zabuton::color(id).map_or(0xF4F2EC, |c| shared::dyes::RGB[c as usize]);
            let shade = {
                let f = |v: u32| ((v as f32) * 0.78) as u32;
                (f(base >> 16 & 255) << 16) | (f(base >> 8 & 255) << 8) | f(base & 255)
            };
            k.b([0.0, 3.0, 0.0], [14.0, 4.0, 14.0], ma(base, shade, Pat::Dots));
            k.b([0.0, 5.4, 0.0], [12.0, 1.0, 12.0], m(base));
            k.b([0.0, 3.0, 0.0], [14.4, 0.4, 14.4], m(shade));
            k.b([0.0, 6.0, 0.0], [1.6, 0.6, 1.6], m(0xE8D8A8));
            for (x, z) in [(7.0, 7.0), (-7.0, 7.0), (7.0, -7.0), (-7.0, -7.0)] {
                k.b([x, 2.6, z], [1.0, 2.0, 1.0], m(0xE8D8A8));
            }
        }
        id if shared::kinchaku::is(id) => {
            // Le kinchaku : une bourse d'etoffe ventrue, froncee au col, son cordon noue en boucle.
            let base = shared::kinchaku::color(id).map_or(0xB07A48, |c| shared::dyes::RGB[c as usize]);
            let shade = {
                let f = |v: u32| ((v as f32) * 0.72) as u32;
                (f(base >> 16 & 255) << 16) | (f(base >> 8 & 255) << 8) | f(base & 255)
            };
            let cloth = ma(base, shade, Pat::Dots);
            k.b([0.0, 4.4, 0.0], [9.0, 7.0, 6.0], cloth);
            k.b([0.0, 1.0, 0.0], [7.0, 1.0, 4.6], mp(shade, Pat::Speck));
            k.b([0.0, 8.8, 0.0], [7.0, 2.0, 5.0], cloth);
            k.b([0.0, 10.4, 0.0], [4.0, 1.4, 3.4], mp(shade, Pat::Bands));
            k.b([0.0, 12.0, 0.0], [5.6, 1.8, 4.0], cloth);
            let cord = m(0xE8D8A8);
            k.b([0.0, 10.4, 1.8], [4.6, 0.6, 0.4], cord);
            k.b([-1.6, 13.8, 0.0], [0.6, 2.6, 0.6], cord);
            k.b([1.6, 13.8, 0.0], [0.6, 2.6, 0.6], cord);
            k.b([0.0, 15.0, 0.0], [3.6, 0.6, 0.6], cord);
            k.b([2.4, 8.6, 2.2], [0.8, 2.4, 0.6], m(0xD84A3A));
        }
        TIPPED_ARROW => {
            k.b([0.0, 7.4, 0.0], [0.7, 12.4, 0.7], ma(0xD8C48A, 0x8A7A44, Pat::Bands));
            k.b([0.0, 14.2, 0.0], [1.6, 1.6, 0.5], m(0xB060C0));
            k.b([0.0, 15.4, 0.0], [0.9, 1.0, 0.45], m(0xB060C0));
            let f = ma(0xF4F4F0, 0x56607A, Pat::Bands);
            k.b([0.0, 3.4, 0.0], [2.6, 3.6, 0.3], f);
            k.b([0.0, 3.4, 0.0], [0.3, 3.6, 2.6], f);
        }
        GOLDEN_DAIKON => {
            // Un daikon dore, ses fanes vertes.
            k.b([0.0, 6.0, 0.0], [3.6, 9.0, 3.6], ma(0xF2C84A, 0xB88A1E, Pat::Bands));
            k.b([0.0, 1.0, 0.0], [1.6, 1.6, 1.6], m(0xE2B84A));
            k.b([-0.8, 12.6, 0.0], [1.0, 4.2, 1.0], m(0x5E9A3E));
            k.b([0.9, 12.2, 0.0], [1.0, 3.4, 1.0], m(0x4A8A34));
        }
        USAGI_FOOT => {
            // Une patte brune aux coussinets sombres.
            k.b([0.0, 7.0, 0.0], [3.4, 9.0, 3.0], ma(0x8A6A4A, 0x5E4632, Pat::Bands));
            k.b([0.0, 2.0, 0.6], [4.4, 2.4, 3.0], m(0x6E543C));
            for x in [-1.4, 0.0, 1.4] {
                k.b([x, 0.8, 1.6], [1.0, 1.0, 0.8], m(0x2E2420));
            }
        }
        EMBER_CREAM => {
            // Une boule de mochi fourree de braise.
            k.b([0.0, 7.0, 0.0], [7.0, 7.0, 4.0], ma(0xE87A2A, 0xB04A18, Pat::Bands));
            k.b([0.0, 7.0, 2.1], [3.6, 3.6, 0.4], m(0xFFD24A));
            k.b([1.6, 9.0, 2.0], [1.2, 1.2, 0.4], m(0xFFF0A0));
        }
        HACHIMITSU => {
            // Le tokkuri plein de miel ambre, une goutte au bord.
            let glaze = ma(0xEDE6D8, 0xC9BFAE, Pat::Bands);
            let honey = ma(0xF2A62A, 0xC87A12, Pat::Bands);
            k.b([0.0, 4.6, 0.0], [8.0, 7.6, 4.0], glaze);
            k.b([0.0, 9.6, 0.0], [4.6, 2.6, 3.0], glaze);
            k.b([0.0, 12.6, 0.0], [2.6, 3.6, 2.2], honey);
            k.b([0.0, 14.8, 0.0], [3.4, 0.9, 2.6], m(0x3A5A8A));
            k.b([0.0, 4.6, 2.05], [5.0, 4.0, 0.2], honey);
            k.b([1.6, 11.2, 1.5], [0.8, 1.4, 0.6], honey);
        }
        id if fune_of(id).is_some_and(|f| !f.1) => fune(k, fune_of(id).map_or(0, |f| f.0)),
        id if fune_of(id).is_some() => {
            // La fune et sa malle a l'arriere.
            fune(k, fune_of(id).map_or(0, |f| f.0));
            k.b([-3.4, 9.6, 0.0], [4.6, 4.2, 4.8], DARKWOOD);
            k.b([-3.4, 11.4, 0.0], [4.8, 0.6, 5.0], LACQUER);
            k.b([-3.4, 10.8, 2.45], [1.0, 1.4, 0.3], GOLD);
        }
        SNOWBALL => {
            // Une boule de neige tassee, quelques eclats de glace.
            let snow = ma(0xF4F8FF, 0xC8D4E8, Pat::Dots);
            k.b([0.0, 6.0, 0.0], [8.0, 8.0, 8.0], snow);
            k.b([0.0, 6.0, 0.0], [9.0, 6.0, 6.0], snow);
            k.b([0.0, 6.0, 0.0], [6.0, 9.0, 6.0], snow);
        }
        XP_BOTTLE => {
            // Une fiole ou tourbillonne le ki vert, bouchee de liege.
            let glass = ma(0x9AE87A, 0x58B848, Pat::Bands);
            k.b([0.0, 5.0, 0.0], [7.0, 7.0, 4.0], glass);
            k.b([0.0, 9.6, 0.0], [3.6, 2.6, 2.6], glass);
            k.b([0.0, 11.6, 0.0], [2.6, 1.6, 2.0], m(0x86583F));
            k.b([1.4, 6.0, 2.05], [1.6, 1.6, 0.2], m(0xE8FFD0));
        }
        LOCKED_SLOT => {
            // Une croix rouge sur un cadre sombre : la case est condamnee.
            let red = m(0xC8382A);
            k.b([0.0, 8.0, 0.0], [13.0, 13.0, 0.6], m(0x3A3040));
            k.seg([-5.0, 3.0], [5.0, 13.0], 2.2, 1.4, red);
            k.seg([5.0, 3.0], [-5.0, 13.0], 2.2, 1.4, red);
        }
        MITSURO => {
            // Un rayon de cire : des alveoles dorees serrees.
            k.b([0.0, 7.0, 0.0], [11.0, 9.0, 2.4], ma(0xE8A82A, 0xB8781E, Pat::Dots));
            for (x, y) in [(-3.0, 9.6), (0.0, 9.6), (3.0, 9.6), (-1.5, 7.0), (1.5, 7.0), (-3.0, 4.4), (0.0, 4.4), (3.0, 4.4)] {
                k.b([x, y, 1.3], [2.2, 2.0, 0.3], m(0xF8D060));
            }
        }
        KUROMITSU => {
            // Un pot de sucre noir, couvercle de bois.
            k.b([0.0, 5.0, 0.0], [6.0, 7.0, 4.0], m(0x3A2418));
            k.b([0.0, 9.4, 0.0], [6.6, 1.4, 4.4], m(0x86583F));
            k.b([0.0, 5.0, 2.05], [3.0, 3.0, 0.2], m(0xC8A060));
        }
        KAPPA_SHELL => {
            // La carapace verte du kappa, ecailles plus claires.
            k.b([0.0, 7.0, 0.0], [10.0, 9.0, 2.6], ma(0x4A8A4A, 0x2E5E2E, Pat::Bands));
            for (x, y) in [(-2.4, 9.4), (2.4, 9.4), (0.0, 6.4), (-2.4, 4.4), (2.4, 4.4)] {
                k.b([x, y, 1.4], [2.4, 2.2, 0.3], m(0x7AB07A));
            }
        }
        // La suika doree : une tranche de suika couverte d'or, ses pepins en or sombre.
        GOLDEN_KABOCHA => wedge(k, ma(0xC8962A, 0xF2C84A, Pat::Bands), ma(0xF2C84A, 0xFFE38A, Pat::Dots)),
        SPIDER_EYE | FERMENTED_EYE => {
            // L'oeil rouge de la tsuchigumo ; fermente, il brunit et se pique de taches.
            let (white, iris) = if id == SPIDER_EYE { (0xC83A4A, 0x2E1A20) } else { (0x8A3A5A, 0x4A6A2A) };
            k.b([0.0, 7.0, 0.0], [7.0, 7.0, 4.0], m(white));
            k.b([0.0, 7.0, 2.1], [3.0, 3.0, 0.3], m(iris));
            k.b([1.4, 9.0, 2.1], [1.0, 1.0, 0.3], m(0xF4F4F0));
        }
        YUREI_TEAR => {
            // Une larme bleu pale qui luit.
            k.b([0.0, 5.0, 0.0], [5.0, 6.0, 3.0], m(0xA8D8F0));
            k.b([0.0, 9.6, 0.0], [3.0, 3.4, 2.0], m(0xC8E8F8));
            k.b([0.0, 12.4, 0.0], [1.4, 2.2, 1.2], m(0xE8F6FF));
        }
        YUREI_VEIL => {
            // Un voile blanc dechire, presque transparent.
            k.b([0.0, 9.0, 0.0], [10.0, 6.0, 0.4], m(0xF0F0F8));
            k.b([-2.6, 4.4, 0.0], [3.6, 3.6, 0.4], m(0xE0E2F0));
            k.b([2.4, 4.0, 0.0], [3.4, 4.4, 0.4], m(0xE0E2F0));
        }
        MOCHI => {
            // Deux mochi poses l'un sur l'autre (le kagami mochi), un agrume dessus.
            k.b([0.0, 3.2, 0.0], [9.0, 4.4, 5.0], m(0xF6F2EA));
            k.b([0.0, 7.4, 0.0], [6.6, 3.6, 4.0], m(0xFFFCF4));
            k.b([0.0, 10.2, 0.0], [2.6, 2.2, 2.6], m(0xF0962A));
        }
        WASHI => {
            // Une feuille de papier aux fibres visibles, un coin replie.
            k.b([0.0, 8.0, 0.0], [11.2, 13.6, 0.3], m(0xF4EEDC));
            k.b([4.6, 13.6, 0.2], [2.0, 2.4, 0.2], m(0xD8CDB0));
            for (x, y) in [(-2.5, 11.0), (1.5, 6.0), (-0.5, 3.5)] {
                k.b([x, y, 0.16], [3.2, 0.5, 0.06], m(0xE2D8BE));
            }
        }
        BOOK => {
            // Reliure japonaise : les pages entre deux plats indigo, la couture d'or le long du dos, et
            // l'etiquette du titre.
            k.b([0.0, 8.0, 0.0], [10.0, 13.2, 2.2], m(0xF2EEE4));
            for z in [-1.25f32, 1.25] {
                k.b([-0.2, 8.0, z], [10.8, 13.6, 0.5], m(0x2E3F7A));
            }
            k.b([-5.3, 8.0, 0.0], [0.6, 13.6, 2.6], m(0x2E3F7A));
            for y in [3.0, 6.0, 9.0, 12.0] {
                k.b([-4.3, y, 1.52], [1.8, 0.5, 0.1], m(0xE2B84A));
            }
            k.b([2.2, 10.4, 1.54], [2.6, 5.2, 0.1], m(0xF2EEE4));
        }
        shared::kaseki::DENSHO => {
            // G18 : le densho, relie de jade, son sceau d'or au milieu du plat.
            k.b([0.0, 8.0, 0.0], [10.0, 13.2, 2.2], m(0xF2EEE4));
            for z in [-1.25f32, 1.25] {
                k.b([-0.2, 8.0, z], [10.8, 13.6, 0.5], m(0x2E8A6A));
            }
            k.b([-5.3, 8.0, 0.0], [0.6, 13.6, 2.6], m(0x1E5A46));
            k.b([0.4, 8.0, 1.54], [3.0, 3.0, 0.1], m(0xE2B84A));
        }
        WRITABLE_BOOK | WRITTEN_BOOK => {
            // Le cahier : la reliure ecrue a couture noire, un fude pose en travers, son manche de bambou, sa
            // pointe trempee d'encre. Le soshi : la reliure vermillon, cousue d'or, son etiquette de titre ecrite.
            let written = id == WRITTEN_BOOK;
            let (cover, thread) = if written { (m(0xA8322A), m(0xE2B84A)) } else { (m(0xD8C8A0), m(0x2A2420)) };
            k.b([0.0, 8.0, 0.0], [10.0, 13.2, 2.2], m(0xF2EEE4));
            for z in [-1.25f32, 1.25] {
                k.b([-0.2, 8.0, z], [10.8, 13.6, 0.5], cover);
            }
            k.b([-5.3, 8.0, 0.0], [0.6, 13.6, 2.6], cover);
            for y in [3.0, 6.0, 9.0, 12.0] {
                k.b([-4.3, y, 1.52], [1.8, 0.5, 0.1], thread);
            }
            k.b([2.2, 10.4, 1.54], [2.6, 5.2, 0.1], m(0xF2EEE4));
            if written {
                for y in [12.0, 10.6, 9.2] {
                    k.b([2.2, y, 1.62], [1.6, 0.4, 0.06], m(0x2A2420));
                }
            } else {
                k.r([1.0, 6.0, 2.2], [1.0, 12.0, 1.0], m(0xB8A060), [0.0, 0.0, -35.0]);
                k.r([4.4, 1.2, 2.2], [1.2, 2.2, 1.2], m(0x1A1614), [0.0, 0.0, -35.0]);
                k.r([-2.4, 10.9, 2.2], [1.2, 0.6, 1.2], m(0x6A5A30), [0.0, 0.0, -35.0]);
            }
        }
        MAKIMONO => {
            // Deux baguettes de bois, la soie violette tendue entre elles, des signes d'or.
            for sx in [-1.0f32, 1.0] {
                k.b([sx * 5.6, 8.0, 0.0], [1.6, 14.8, 1.6], m(0x86583F));
                k.b([sx * 5.6, 15.7, 0.0], [1.0, 0.6, 1.0], m(0xE2B84A));
                k.b([sx * 5.6, 0.3, 0.0], [1.0, 0.6, 1.0], m(0xE2B84A));
            }
            k.b([0.0, 8.0, 0.0], [9.8, 12.4, 0.3], m(0x8A4AC8));
            for (x, y) in [(-2.0, 11.0), (1.0, 9.0), (-1.0, 6.0), (2.2, 4.0)] {
                k.b([x, y, 0.18], [1.2, 2.8, 0.1], m(0xE2B84A));
            }
        }
        KOBAN => {
            let g = ma(0xE8B93A, 0xB8861E, Pat::Bands);
            k.b([0.0, 8.0, 0.0], [5.2, 11.4, 0.8], g);
            k.b([0.0, 8.0, 0.0], [6.6, 9.0, 0.8], g);
            k.b([0.0, 8.0, 0.0], [7.4, 6.0, 0.8], g);
            for y in [11.6, 4.4] {
                k.b([0.0, y, 0.0], [2.0, 1.5, 1.0], m(0xB07C1E));
            }
            k.b([0.0, 8.0, 0.0], [1.2, 2.2, 1.0], m(0xFFE38A));
        }
        YUMI => {
            // Arc long asymetrique : la poignee est au tiers inferieur.
            let pts = [[1.6, 0.2], [-0.4, 2.4], [-1.5, 5.0], [-1.9, 8.0], [-1.4, 11.0], [-0.3, 13.6], [1.6, 15.8]];
            k.line(&pts, 0.95, 0.95, mp(0x3A2A2A, Pat::Metal));
            for i in [1, 2, 4, 5] {
                k.b([pts[i][0], pts[i][1], 0.0], [1.4, 0.7, 1.4], RED);
            }
            k.r([-1.7, 6.4, 0.0], [1.5, 2.4, 1.5], ma(0xECE2C6, 0x8A7A5A, Pat::Wrap), [0.0, 0.0, 6.0]);
            k.seg([1.5, 0.5], [1.5, 15.5], 0.5, 0.5, m(0xECE2C6));
            for p in [pts[0], pts[6]] {
                k.b([p[0], p[1], 0.0], [1.2, 0.8, 1.2], GOLD);
            }
        }
        // L'omamori d'immortalite : une bourse de brocart rouge semee d'or, au sommet arrondi, nouee d'un cordon
        // violet ; une bande blanche brodee au milieu, et deux glands d'or qui pendent.
        OMAMORI => {
            k.b([0.0, 6.0, 0.0], [7.0, 9.0, 2.2], ma(0xC8283A, 0xE8C050, Pat::Dots));
            k.b([0.0, 11.0, 0.0], [5.6, 1.2, 2.1], ma(0xC8283A, 0xE8C050, Pat::Dots));
            k.b([0.0, 11.9, 0.0], [3.6, 0.8, 2.0], m(0xB02234));
            k.b([0.0, 6.6, 1.15], [3.0, 5.2, 0.2], m(0xF4F0E4));
            k.b([0.0, 7.6, 1.3], [1.6, 0.4, 0.2], m(0x8A1C28));
            k.b([0.0, 6.4, 1.3], [0.4, 2.4, 0.2], m(0x8A1C28));
            k.b([0.0, 12.8, 0.0], [1.6, 1.4, 1.6], m(0x7A4AA8));
            k.seg([-0.4, 13.2], [-2.6, 15.4], 0.45, 0.45, m(0x7A4AA8));
            k.seg([0.4, 13.2], [2.6, 15.4], 0.45, 0.45, m(0x7A4AA8));
            for x in [-2.0, 2.0] {
                k.b([x, 0.6, 0.0], [0.9, 2.0, 0.9], m(0xE8C050));
            }
        }
        // La fiole du mauvais presage : un tokkuri de laque noire veine de vert sombre, un masque d'oni rouge peint sur
        // la panse, un ofuda pourpre noue au col d'une corde de chanvre, un bouchon de bronze verdi.
        OMINOUS_BOTTLE => {
            let lacquer = ma(0x1E2226, 0x2E5A4A, Pat::Bands);
            k.b([0.0, 4.6, 0.0], [8.0, 7.6, 4.0], lacquer);
            k.b([0.0, 9.6, 0.0], [4.6, 2.6, 3.0], lacquer);
            k.b([0.0, 12.4, 0.0], [2.6, 3.2, 2.2], m(0x24302C));
            k.b([0.0, 14.5, 0.0], [3.2, 1.2, 2.6], m(0x4A7A62));
            // Le masque d'oni : le visage rouge, deux cornes claires, les yeux et la bouche d'or.
            k.b([0.0, 4.8, 2.05], [4.6, 4.2, 0.2], m(0xB8282E));
            for x in [-1.6, 1.6] {
                k.b([x, 7.4, 2.05], [0.8, 1.4, 0.2], m(0xE8DCC0));
                k.b([x * 0.6, 5.6, 2.2], [1.0, 0.6, 0.2], m(0xE8C050));
            }
            k.b([0.0, 3.6, 2.2], [2.4, 0.6, 0.2], m(0xE8C050));
            // L'ofuda et sa corde.
            k.b([2.4, 9.4, 1.7], [1.4, 3.6, 0.2], m(0x6A3A8A));
            k.b([0.0, 11.1, 0.0], [5.0, 0.7, 3.4], m(0xB89A62));
        }
        // Le dokyu : une crosse de bois cerclee d'or, un arc laque noir aux bouts rouges, sa corde, la noix de fer.
        DOKYU => {
            k.b([0.0, 6.6, 0.0], [1.7, 11.4, 1.5], DARKWOOD);
            k.b([0.0, 1.4, 0.0], [2.2, 2.6, 1.9], WOOD);
            for y in [4.4, 10.4] {
                k.b([0.0, y, 0.0], [2.0, 0.6, 1.8], GOLD);
            }
            let prod = [[-7.2, 10.6], [-4.2, 12.3], [0.0, 13.0], [4.2, 12.3], [7.2, 10.6]];
            k.line(&prod, 0.9, 1.1, BLACK);
            for p in [prod[0], prod[4]] {
                k.b([p[0], p[1], 0.0], [1.3, 1.3, 1.3], RED);
            }
            k.seg([-7.0, 10.6], [0.0, 8.4], 0.35, 0.35, m(0xECE2C6));
            k.seg([7.0, 10.6], [0.0, 8.4], 0.35, 0.35, m(0xECE2C6));
            k.b([0.0, 8.4, 0.0], [1.2, 1.0, 1.9], IRON);
            k.b([0.0, 5.6, 1.1], [0.7, 1.8, 0.7], IRON);
        }
        YARI => {
            k.b([0.0, 5.8, 0.0], [1.1, 10.4, 1.1], LACQUER);
            k.b([0.0, 0.4, 0.0], [1.5, 0.8, 1.5], IRON);
            k.b([0.0, 10.2, 0.0], [1.8, 1.0, 1.8], RED);
            k.b([0.0, 11.1, 0.0], [1.6, 0.6, 1.6], GOLD);
            k.b([0.0, 13.0, 0.0], [1.6, 3.2, 0.5], STEEL);
            k.b([0.0, 13.2, 0.0], [0.5, 3.4, 0.8], mp(0x9AA2B2, Pat::Metal));
            k.b([0.0, 15.0, 0.0], [1.0, 1.0, 0.45], STEEL);
            k.b([0.0, 15.8, 0.0], [0.5, 0.6, 0.4], STEEL);
        }
        NAGINATA => {
            k.b([0.0, 5.0, 0.0], [1.1, 9.2, 1.1], BLACK);
            k.b([0.0, 0.4, 0.0], [1.5, 0.8, 1.5], GOLD);
            for y in [3.0, 6.6] {
                k.b([0.0, y, 0.0], [1.4, 0.6, 1.4], GOLD);
            }
            k.b([0.0, 9.5, 0.0], [1.5, 0.8, 1.5], RED);
            k.b([0.0, 10.1, 0.0], [2.4, 0.5, 1.9], GOLD);
            blade(k, &[[0.0, 10.3], [-0.1, 12.2], [-0.8, 14.0], [-2.0, 15.5]], 2.0, 2);
        }
        TANTO => {
            let y = hilt(k, 3.0, 2.6, 2);
            blade(k, &[[0.0, y], [-0.1, y + 2.6], [-0.5, y + 4.8]], 1.4, 2);
        }
        TETSUBO => {
            k.b([0.0, 0.4, 0.0], [2.2, 0.8, 2.2], STEEL);
            k.b([0.0, 2.9, 0.0], [1.4, 4.4, 1.4], ma(0x2C2A36, 0xC0362C, Pat::Wrap));
            k.b([0.0, 5.3, 0.0], [2.1, 0.6, 2.1], GOLD);
            let iron = mp(0x4A4E5A, Pat::Speck);
            for (y, h, w) in [(7.1, 3.2, 2.3), (10.2, 3.2, 2.9), (13.4, 3.4, 3.5)] {
                k.b([0.0, y, 0.0], [w, h, w], iron);
                // Clous : deux rangs par troncon, sur les quatre faces.
                for dy in [-0.8, 0.8] {
                    for (sx, sz) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                        k.b([sx * w / 2.0, y + dy, sz * w / 2.0], [0.8, 0.8, 0.8], STEEL);
                    }
                }
            }
            k.b([0.0, 15.4, 0.0], [2.6, 0.7, 2.6], iron);
        }
        KUNAI => {
            let iron = mp(0x565C6A, Pat::Metal);
            k.ring([0.0, 1.3, 0.0], 2.6, 0.6, 0.6, iron);
            k.turn(0, [90.0, 0.0, 0.0], [0.0, 1.3, 0.0]);
            k.b([0.0, 4.2, 0.0], [0.9, 3.4, 0.9], ma(0x2C2A36, 0x6A6E7A, Pat::Bands));
            for (y, h, w) in [(5.9, 0.7, 1.6), (6.8, 1.3, 2.7), (8.2, 1.6, 2.1), (9.6, 1.3, 1.4), (10.7, 1.0, 0.7)] {
                k.b([0.0, y, 0.0], [w, h, 0.5], iron);
            }
            k.b([0.0, 8.2, 0.0], [0.5, 4.6, 0.8], STEEL);
        }
        SHIELD => {
            // Pavois tate : planches, traverses de fer, et le mon rouge au centre.
            k.b([0.0, 7.6, 0.0], [10.0, 14.4, 1.0], WOOD);
            k.b([0.0, 15.2, 0.0], [10.8, 1.0, 1.4], DARKWOOD);
            for y in [3.6, 11.8] {
                k.b([0.0, y, 0.55], [10.0, 0.9, 0.5], IRON);
                for x in [-4.0, 0.0, 4.0] {
                    k.b([x, y, 0.8], [0.6, 0.6, 0.4], STEEL);
                }
            }
            k.b([0.0, 7.7, 0.6], [4.4, 2.8, 0.3], RED);
            k.b([0.0, 7.7, 0.6], [2.8, 4.4, 0.3], RED);
            k.b([0.0, 7.7, 0.62], [3.6, 3.6, 0.3], RED);
            k.b([0.0, 7.7, 0.8], [1.4, 1.4, 0.2], WHITE);
            k.r([0.0, 5.6, -2.6], [1.0, 11.0, 0.8], DARKWOOD, [-24.0, 0.0, 0.0]);
        }
        COOKED_RICE => {
            let y = bowl(k, m(0xECF0F4), WHITE);
            k.hoop([0.0, 3.4, 0.0], 10.0, 0.6, 0.5, m(0x3A5A9A));
            k.disc([0.0, y + 0.5, 0.0], 8.6, 1.2, RICE);
            k.disc([0.0, y + 1.5, 0.0], 6.6, 1.2, RICE);
            k.disc([0.0, y + 2.4, 0.0], 4.0, 0.9, RICE);
            k.b([0.2, y + 3.0, 0.0], [1.3, 0.6, 1.3], m(0xC0362C));
        }
        MISO_SOUP => {
            let y = bowl(k, m(0x9A2E28), m(0x2C2A36));
            k.hoop([0.0, 5.2, 0.0], 10.7, 0.3, 0.9, GOLD);
            k.disc([0.0, y, 0.0], 8.8, 0.6, ma(0xC89A56, 0xE0BC80, Pat::Dots));
            k.b([-1.4, y + 0.5, -1.0], [1.5, 0.8, 1.5], WHITE);
            k.b([1.6, y + 0.5, 0.8], [1.5, 0.8, 1.5], WHITE);
            k.b([-1.6, y + 0.4, 1.8], [1.0, 0.5, 1.0], m(0x7AB84A));
            k.b([1.2, y + 0.4, -1.8], [1.0, 0.5, 1.0], m(0x7AB84A));
            k.b([0.2, y + 0.4, -0.2], [1.6, 0.4, 0.8], m(0x24382C));
        }
        KINOKO_JIRU => {
            // Un bol laque de bois, un bouillon brun, des lamelles de shiitake et un quartier rouge.
            let y = bowl(k, m(0x5E3A26), m(0x2C2A36));
            k.disc([0.0, y, 0.0], 8.8, 0.6, ma(0x8E5A34, 0xA8704A, Pat::Dots));
            k.b([-1.6, y + 0.5, -0.8], [2.0, 0.7, 1.4], m(0x9A6238));
            k.b([1.4, y + 0.5, 1.2], [2.0, 0.7, 1.4], m(0x9A6238));
            k.b([1.2, y + 0.5, -1.6], [1.4, 0.6, 1.2], m(0xD8322A));
            k.b([-0.6, y + 0.4, 1.8], [1.0, 0.5, 1.0], m(0x7AB84A));
        }
        BOWL => {
            bowl(k, m(0x9A6A42), m(0x5E3A26));
        }
        NABE => {
            // Marmite de terre (donabe), fumante de legumes.
            let clay = m(0x7A4E3A);
            k.disc([0.0, 0.5, 0.0], 8.0, 1.0, clay);
            k.disc([0.0, 2.0, 0.0], 12.0, 2.0, clay);
            k.hoop([0.0, 4.2, 0.0], 13.0, 2.4, 1.1, clay);
            for sx in [-1.0, 1.0] {
                k.b([sx * 6.6, 4.6, 0.0], [1.6, 1.0, 2.8], clay);
            }
            k.disc([0.0, 4.6, 0.0], 11.0, 0.6, ma(0xD8B060, 0xF0D8A0, Pat::Dots));
            k.b([-2.2, 5.2, -1.8], [3.2, 1.0, 2.8], ma(0xD8E8A8, 0xF4F8E0, Pat::Bands));
            k.b([2.0, 5.2, -2.0], [2.4, 0.9, 2.4], mp(0x8A5A3A, Pat::Plain));
            k.b([2.0, 5.7, -2.0], [1.2, 0.3, 0.4], m(0xF2E8C8));
            k.b([2.0, 5.7, -2.0], [0.4, 0.3, 1.2], m(0xF2E8C8));
            k.b([-2.0, 5.2, 2.2], [2.2, 1.0, 2.2], WHITE);
            k.b([1.2, 5.1, 2.0], [1.6, 0.6, 1.6], m(0xF08A24));
            k.r([3.2, 5.2, 0.6], [1.0, 0.9, 3.0], ma(0xE8F0C8, 0x7AB84A, Pat::Bands), [0.0, 30.0, 0.0]);
        }
        GREEN_TEA => {
            // Tasse yunomi en celadon ; un brin de the s'y tient debout, signe de chance.
            let cup = m(0x8FB8A4);
            k.disc([0.0, 0.4, 0.0], 4.6, 0.8, m(0x6A9A86));
            k.disc([0.0, 1.2, 0.0], 5.6, 0.8, cup);
            k.hoop([0.0, 4.2, 0.0], 7.4, 6.0, 0.9, cup);
            k.hoop([0.0, 3.0, 0.0], 7.7, 0.7, 0.5, m(0x3A5A9A));
            k.disc([0.0, 6.2, 0.0], 5.8, 0.5, m(0x8ABA3E));
            k.b([0.7, 6.8, 0.4], [0.5, 1.0, 0.5], m(0x4E7A2A));
        }
        TOFU => {
            k.b([0.0, 0.25, 0.0], [10.0, 0.5, 7.6], HINOKI);
            k.b([0.0, 2.7, 0.0], [8.0, 4.4, 6.0], m(0xF7F2E0));
            k.b([0.0, 5.1, 0.0], [1.8, 0.5, 1.8], m(0x7AB84A));
            k.b([0.3, 5.5, 0.2], [0.9, 0.4, 0.9], m(0xF2C84A));
        }
        EDAMAME => {
            let pod = mp(0x6AAA3E, Pat::Speck);
            for (a, b) in [([-6.0f32, 3.0f32], [5.0f32, 6.6f32]), ([-4.6, 9.6], [6.0, 8.0])] {
                k.seg(a, b, 1.7, 1.4, pod);
                for t in [0.22, 0.5, 0.78] {
                    k.b([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, 0.0], [2.3, 2.3, 1.9], pod);
                }
                k.seg(b, [b[0] + 1.4, b[1] + 0.9], 0.6, 0.6, DARKWOOD);
            }
        }
        RAW_BIRD => {
            let p = mp(0xF4B8A8, Pat::Speck);
            k.ball([-1.6, 4.4, 0.0], 3.6, p);
            k.b([2.0, 3.8, 0.0], [3.4, 3.4, 3.2], p);
            k.b([4.4, 3.4, 0.0], [2.2, 2.0, 2.0], p);
            k.seg([5.0, 3.2], [8.4, 2.0], 1.1, 1.1, IVORY);
            k.b([8.6, 2.6, 0.0], [1.3, 1.3, 1.3], IVORY);
            k.b([8.9, 1.4, 0.0], [1.3, 1.3, 1.3], IVORY);
            k.shift(0, [-2.6, 0.0, 0.0]);
        }
        YAKITORI => {
            k.b([0.0, 8.0, 0.0], [0.6, 16.0, 0.6], m(0xD8C48A));
            let glaze = ma(0xB8682E, 0x6E3A1A, Pat::Bands);
            let negi = ma(0xE4EEC0, 0x7AB84A, Pat::Bands);
            for (y, mat, w) in [(13.6, glaze, 3.0), (11.2, negi, 2.6), (8.9, glaze, 3.0), (6.6, negi, 2.6), (4.3, glaze, 3.0)] {
                k.b([0.0, y, 0.0], [w, 2.0, w * 0.86], mat);
            }
        }
        RAW_FISH => fish(k, ma(0x3F7AB8, 0x4E8CCB, Pat::Scales), m(0xE4ECF4), m(0x2E5A8E)),
        COOKED_FISH => {
            fish(k, ma(0xB8824A, 0x5E3420, Pat::Bands), m(0xE8C890), m(0x8A5A30));
            k.b([0.0, 5.0, 0.0], [17.0, 0.5, 0.5], m(0xD8C48A));
        }
        COOKED_SABA => {
            fish(k, ma(0xA8783E, 0x4E2E1A, Pat::Bands), m(0xE6CC98), m(0x7A5028));
            k.b([0.0, 5.0, 0.0], [17.0, 0.5, 0.5], m(0xD8C48A));
        }
        RAW_SAKE => fish(k, ma(0x7E8AA4, 0x2E3244, Pat::Dots), m(0xF2C4B0), m(0xD86A58)),
        // Le nettaigyo : la robe du kumanomi, orange barree de blanc.
        NETTAIGYO => {
            fish(k, ma(0xF2862A, 0xFFB060, Pat::Bands), m(0xFFF4E8), m(0x1E1C28));
            for x in [-3.4, 1.6] {
                k.b([x, 5.0, 0.0], [0.9, 4.6, 2.6], WHITE);
            }
        }
        // Le seau ou nage un otamajakushi : une tete ronde et sombre, sa queue.
        OTAMA_BUCKET => {
            pail(k, Some(ma(0x3F86D6, 0xA8D4FF, Pat::Dots)));
            k.b([-0.8, 8.8, 0.0], [2.0, 1.4, 1.6], m(0x3C3028));
            k.r([2.6, 8.9, 0.0], [2.0, 0.8, 0.3], m(0x5A4A3C), [0.0, 0.0, 12.0]);
            k.b([-1.8, 9.6, 1.4], [0.5, 0.5, 0.3], WHITE);
        }
        // Les armures d'omugai : une coque bombee a la teinte de leur matiere, cerclee de deux bandes.
        OMUGAI_YOROI_COPPER | OMUGAI_YOROI_IRON | OMUGAI_YOROI_GOLD | OMUGAI_YOROI_DIAMOND | OMUGAI_YOROI_TAMAHAGANE => {
            let (body, band) = match id {
                OMUGAI_YOROI_COPPER => (0xD8784A, 0x9A4A2A),
                OMUGAI_YOROI_IRON => (0xD2D6DA, 0x8E949C),
                OMUGAI_YOROI_GOLD => (0xF6CC48, 0xB8862A),
                OMUGAI_YOROI_DIAMOND => (0x60DCD6, 0x2E9A96),
                _ => (0x5C4A68, 0x3A2E44),
            };
            k.b([0.0, 7.0, 0.0], [9.0, 6.0, 3.0], ma(body, band, Pat::Bands));
            k.b([0.0, 13.6, 0.0], [6.0, 1.2, 2.6], m(body));
            for x in [-5.0, 5.0] {
                k.b([x, 7.0, 0.0], [0.8, 6.2, 3.2], m(band));
            }
        }
        // L'umi-no-kokoro : une perle bleue des grands fonds, une spirale claire qui y tourne, un eclat de lumiere.
        UMI_KOKORO => {
            let deep = mp(0x2A6AB8, Pat::Glow);
            k.b([0.0, 8.0, 0.0], [6.0, 6.0, 6.0], deep);
            k.b([0.0, 8.0, 0.0], [7.0, 4.0, 4.0], deep);
            k.b([0.0, 8.0, 0.0], [4.0, 7.0, 4.0], deep);
            k.b([0.0, 8.0, 0.0], [4.0, 4.0, 7.0], deep);
            k.b([1.0, 9.0, 3.6], [2.4, 0.6, 0.2], m(0x9AE0F0));
            k.b([-0.6, 7.4, 3.6], [0.6, 2.4, 0.2], m(0x9AE0F0));
            k.b([-1.4, 10.0, 3.6], [0.8, 0.8, 0.2], m(0xFFFFFF));
        }
        // Une rekōdo : un disque de laque noire, ses sillons qui brillent, son etiquette de couleur (une par
        // morceau) et son trou.
        _ if shared::chikuonki::disc(id).is_some() => {
            let k2 = shared::chikuonki::disc(id).unwrap_or(0);
            let lacquer = mp(0x201C28, Pat::Metal);
            k.b([0.0, 8.0, 0.0], [14.0, 6.0, 0.6], lacquer);
            k.b([0.0, 8.0, 0.0], [6.0, 14.0, 0.6], lacquer);
            k.b([0.0, 8.0, 0.0], [11.6, 11.6, 0.6], lacquer);
            k.b([3.6, 11.6, 0.0], [2.6, 0.5, 0.7], m(0x5E5A70));
            k.b([-3.8, 4.6, 0.0], [2.2, 0.5, 0.7], m(0x4A4658));
            k.b([0.0, 8.0, 0.0], [5.0, 5.0, 0.8], m(DISC_LABELS[k2 % DISC_LABELS.len()]));
            k.b([0.0, 9.4, 0.0], [3.0, 0.6, 0.9], m(DISC_INKS[k2 % DISC_INKS.len()]));
            k.b([0.0, 8.0, 0.0], [1.0, 1.0, 1.0], INK);
        }
        // Le hake : un manche de bambou, une virole d'akagane, un large pinceau de crins clairs.
        shared::hakkutsu::HAKE => {
            k.b([0.0, 4.0, 0.0], [1.6, 8.0, 1.6], BAMBOO);
            k.b([0.0, 0.4, 0.0], [1.9, 0.8, 1.9], DARKWOOD);
            k.b([0.0, 8.8, 0.0], [4.6, 1.8, 2.0], mp(0xD07A4A, Pat::Metal));
            k.b([0.0, 12.0, 0.0], [5.4, 4.6, 1.8], ma(0xEAD8B0, 0xC8B088, Pat::Grain));
            k.b([0.0, 14.6, 0.0], [5.0, 0.8, 1.4], m(0xB8A078));
        }
        // Le yoroi-kake : son socle laque, ses montants, sa barre d'epaules vermillon, son pommeau.
        shared::yoroikake::YOROI_KAKE => {
            k.b([0.0, 0.6, 0.0], [11.0, 1.2, 5.0], m(0x2A2228));
            k.b([0.0, 6.5, 0.0], [1.6, 11.0, 1.6], m(0x96643A));
            k.b([0.0, 6.0, 0.0], [7.0, 1.2, 1.4], m(0x704828));
            k.b([0.0, 12.6, 0.0], [12.0, 1.8, 1.8], m(0xC0392B));
            k.b([0.0, 15.0, 0.0], [2.4, 2.2, 2.4], m(0x2A2228));
        }
        // Un tesson de haniwa : un eclat de terre cuite, son motif grave en brun sur la face, ses bords casses.
        _ if shared::hakkutsu::motif(id).is_some() => {
            let k2 = shared::hakkutsu::motif(id).unwrap_or(0) as u8;
            let clay = m(0xC4693E);
            k.b([0.0, 8.0, 0.0], [11.0, 11.0, 1.0], ma(0xC4693E, 0x5A2A1A, Pat::Motif(k2)));
            k.b([-6.0, 9.0, 0.0], [1.4, 7.0, 0.9], clay);
            k.b([6.0, 7.0, 0.0], [1.4, 6.0, 0.9], clay);
            k.b([1.0, 14.0, 0.0], [7.0, 1.4, 0.9], clay);
            k.b([-1.0, 2.0, 0.0], [6.0, 1.4, 0.9], clay);
        }
        // L'eclat de rekōdo : un morceau de laque noire, un coin d'etiquette.
        _ if id == shared::chikuonki::KAKERA => {
            let lacquer = mp(0x201C28, Pat::Metal);
            k.b([-1.0, 9.0, 0.0], [8.0, 6.0, 0.6], lacquer);
            k.b([1.4, 5.4, 0.0], [5.0, 5.0, 0.6], lacquer);
            k.b([-3.0, 11.0, 0.0], [3.0, 2.0, 0.8], m(0x2E9A8A));
            k.b([2.4, 6.2, 0.0], [2.0, 0.5, 0.7], m(0x5E5A70));
        }
        // La coquille d'omugai : un disque enroule, blanc raye de roux, son ombilic sombre.
        OMUGAI_KARA => {
            k.b([0.0, 8.0, 0.0], [7.0, 7.0, 3.0], ma(0xF0E8D6, 0xAA5434, Pat::Bands));
            k.b([0.0, 8.0, 3.1], [2.0, 2.0, 0.2], m(0x5C3C30));
            k.b([4.0, 11.0, 3.1], [1.0, 3.0, 0.2], m(0xAA5434));
        }
        // Le seau d'io-mochi : le mochi de soufre serre dedans, ses yeux qui depassent.
        IO_MOCHI_BUCKET => {
            pail(k, None);
            k.b([0.0, 9.2, 0.0], [4.6, 2.2, 4.6], m(0xEED656));
            k.b([0.0, 11.0, 0.0], [3.6, 0.6, 3.6], m(0xFCEC96));
            for x in [-1.6, 1.6] {
                k.b([x, 9.6, 4.7], [0.6, 0.8, 0.2], INK);
            }
        }
        // Le seau ou nage un osanshouo : sa tete rose, ses branchies, sa queue.
        OSANSHOUO_BUCKET => {
            pail(k, Some(ma(0x3F86D6, 0xA8D4FF, Pat::Dots)));
            k.b([-1.0, 8.8, 0.0], [2.2, 1.3, 1.6], m(0xF4B0CC));
            k.r([2.8, 8.9, 0.0], [2.2, 0.9, 0.3], m(0xF4B0CC), [0.0, 0.0, 10.0]);
            for (y, a) in [(10.6, 30.0), (9.2, 0.0)] {
                k.r([-3.6, y, 0.0], [1.0, 0.35, 0.3], m(0xC8627E), [0.0, 0.0, a]);
            }
            k.b([-2.2, 9.4, 1.4], [0.45, 0.45, 0.3], INK);
        }
        // Les seaux ou nage un poisson : l'eau, et le poisson qui y tourne.
        SABA_BUCKET | SAKE_BUCKET | FUGU_BUCKET | NETTAIGYO_BUCKET => {
            pail(k, Some(ma(0x3F86D6, 0xA8D4FF, Pat::Dots)));
            let (body, fin) = match id {
                SABA_BUCKET => (m(0x3E84A0), m(0x2C6274)),
                SAKE_BUCKET => (m(0xEE8C74), m(0xC85E48)),
                NETTAIGYO_BUCKET => (m(0xF2862A), m(0xF6F4EE)),
                _ => (m(0xE2B44A), m(0x8E6424)),
            };
            k.b([0.0, 8.6, 0.0], [3.6, 1.3, 1.6], body);
            k.r([4.2, 8.9, 0.0], [1.2, 1.0, 0.4], fin, [0.0, 0.0, 30.0]);
            k.b([-2.2, 9.4, 1.0], [0.5, 0.5, 0.4], INK);
        }
        FUGU => {
            // Poisson-globe : dos tachete, ventre blanc, piquants et petites nageoires.
            let skin = ma(0xD8B04A, 0x5E4420, Pat::Dots);
            k.ball([0.0, 5.0, 0.0], 4.4, skin);
            k.disc([0.0, 2.0, 0.0], 7.4, 1.6, m(0xF7F2E0));
            k.disc([0.0, 3.4, 0.0], 9.0, 1.3, m(0xF7F2E0));
            for (x, y, z) in [(0.0, 9.6, 0.0), (-2.6, 8.8, 1.6), (2.4, 8.9, -1.4), (1.6, 8.4, 3.0), (-1.4, 8.4, -3.0), (-0.6, 6.4, 4.6), (2.8, 6.4, 3.4)] {
                k.b([x, y, z], [0.6, 0.7, 0.6], m(0xF7F2E0));
            }
            k.r([5.4, 6.4, 0.0], [2.2, 1.6, 0.5], m(0x8A6A2A), [0.0, 0.0, 30.0]);
            k.r([5.4, 4.2, 0.0], [2.2, 1.6, 0.5], m(0x8A6A2A), [0.0, 0.0, -30.0]);
            k.b([0.4, 5.0, 4.5], [2.0, 1.4, 0.5], m(0x8A6A2A));
            k.b([-3.0, 6.6, 3.2], [1.5, 1.5, 0.5], WHITE);
            k.b([-3.1, 6.6, 3.4], [0.8, 0.8, 0.4], INK);
            k.b([-4.6, 4.6, 0.0], [0.7, 1.0, 1.6], m(0xE88A8A));
        }
        SUSHI => {
            // Deux nigiri sur leur planche (geta).
            k.b([0.0, 1.6, 0.0], [12.0, 0.8, 6.0], HINOKI);
            for sx in [-1.0, 1.0] {
                k.b([sx * 4.2, 0.6, 0.0], [1.0, 1.2, 6.0], HINOKI);
            }
            k.b([-2.9, 2.9, 0.0], [4.0, 1.8, 3.0], RICE);
            k.b([-2.9, 4.1, 0.0], [4.6, 0.9, 3.4], ma(0xF08A5A, 0xFFD9C0, Pat::Bands));
            k.b([2.9, 2.9, 0.0], [4.0, 1.8, 3.0], RICE);
            k.b([2.9, 4.1, 0.0], [4.6, 0.9, 3.4], m(0xF2C84A));
            k.b([2.9, 3.5, 0.0], [1.2, 2.5, 3.6], SEAWEED);
            k.b([5.0, 2.5, 2.0], [1.4, 1.0, 1.4], m(0xF4B8C0));
        }
        NORI => {
            k.r([0.0, 0.4, 0.0], [9.0, 0.5, 8.0], SEAWEED, [0.0, 8.0, 0.0]);
            k.r([0.6, 0.9, 0.3], [9.0, 0.5, 8.0], SEAWEED, [0.0, -6.0, 0.0]);
            k.r([-0.3, 1.4, 0.0], [9.0, 0.5, 8.0], SEAWEED, [0.0, 16.0, 0.0]);
        }
        TEA_LEAF => {
            k.seg([0.0, 0.4], [0.0, 9.0], 0.7, 0.7, m(0x6A7A34));
            k.seg([0.0, 3.0], [-4.6, 7.2], 2.6, 0.5, LEAF);
            k.seg([0.0, 5.2], [4.6, 9.6], 2.6, 0.5, LEAF);
            k.seg([0.0, 8.4], [-3.2, 13.0], 2.4, 0.5, LEAF);
            k.seg([0.0, 9.0], [0.8, 14.0], 1.7, 0.5, mp(0x8AC85A, Pat::Grain));
        }
        KABOCHA_SLICE => wedge(k, mp(0x2E5A34, Pat::Speck), mp(0xF09A2A, Pat::Speck)),
        ROAST_KABOCHA => wedge(k, mp(0x26402A, Pat::Speck), ma(0xD87A22, 0x7A4420, Pat::Dots)),
        TAMAGOYAKI => {
            let egg = ma(0xF2C84A, 0xC8922A, Pat::Bands);
            for i in 0..3 {
                let x = -3.5 + i as f32 * 3.5;
                k.b([x, 2.6, 0.0], [3.1, 4.4, 5.4], egg);
                k.b([x, 4.95, 0.0], [3.1, 0.3, 5.4], m(0xD8922A));
            }
            k.b([6.4, 1.0, 1.4], [2.4, 2.0, 2.4], WHITE);
            k.b([6.4, 2.2, 1.4], [1.2, 0.5, 1.2], WHITE);
        }
        BENTO => {
            k.b([0.0, 0.5, 0.0], [12.0, 1.0, 8.0], BLACK);
            k.ring([0.0, 2.3, 0.0], 8.0, 2.6, 0.7, BLACK);
            // La couronne est carree : on l'etire en rectangle avec deux flancs.
            for sx in [-1.0, 1.0] {
                k.b([sx * 5.65, 2.3, 0.0], [0.7, 2.6, 8.0], BLACK);
                k.b([sx * 4.6, 2.3, -3.65], [1.6, 2.6, 0.7], BLACK);
                k.b([sx * 4.6, 2.3, 3.65], [1.6, 2.6, 0.7], BLACK);
            }
            k.b([0.4, 2.3, 0.0], [0.5, 2.4, 6.8], RED);
            k.b([-2.6, 2.6, 0.0], [5.4, 1.4, 6.6], RICE);
            k.b([-2.6, 3.5, 0.0], [1.4, 0.6, 1.4], RED);
            k.b([1.9, 2.8, -1.9], [2.2, 1.6, 2.6], ma(0xF2C84A, 0xC8922A, Pat::Bands));
            k.b([4.1, 2.7, -1.9], [1.9, 1.4, 2.6], ma(0xF08A5A, 0xFFD9C0, Pat::Bands));
            k.b([3.0, 2.7, 1.7], [4.4, 1.4, 2.8], ma(0x4E9A3E, 0x2E6A2A, Pat::Dots));
            k.b([2.4, 3.5, 1.6], [1.2, 0.4, 1.2], m(0xF08A24));
            for z in [4.5, 5.2] {
                k.b([0.0, 1.3, z], [11.0, 0.45, 0.45], LACQUER);
            }
        }
        SHEARS => {
            // Ciseaux japonais d'une seule piece, en U.
            let iron = mp(0x565C6A, Pat::Metal);
            k.line(&[[-1.1, 3.0], [-1.3, 1.0], [0.0, 0.3], [1.3, 1.0], [1.1, 3.0]], 0.9, 0.8, iron);
            k.seg([-1.1, 2.6], [-1.0, 8.4], 0.9, 0.8, iron);
            k.seg([1.1, 2.6], [1.0, 8.4], 0.9, 0.8, iron);
            k.segz([-1.0, 8.0], [-0.1, 15.0], -0.25, 1.5, 0.4, STEEL);
            k.segz([1.0, 8.0], [0.1, 15.0], 0.25, 1.5, 0.4, STEEL);
        }
        SADDLE => {
            // Kura : la selle laquee, son coussin rouge, ses deux arcons, ses etrivieres et ses abumi dores.
            k.b([0.0, 6.0, 0.0], [12.0, 2.6, 8.0], LACQUER);
            k.b([0.0, 7.6, 0.0], [8.0, 1.0, 6.4], RED);
            k.b([-5.6, 8.8, 0.0], [1.8, 4.2, 7.0], LACQUER);
            k.b([5.6, 8.0, 0.0], [1.8, 2.8, 7.0], LACQUER);
            k.b([-5.6, 10.6, 0.0], [2.0, 0.6, 7.2], GOLD);
            for z in [4.3, -4.3] {
                k.b([0.0, 2.8, z], [1.0, 5.2, 0.5], mp(0x5E3A22, Pat::Speck));
                k.b([0.0, 0.6, z], [3.4, 1.2, 1.8], GOLD);
            }
        }
        BAJO_LEATHER | BAJO_IRON | BAJO_GOLD | BAJO_DIAMOND | BAJO_TAMAHAGANE | BAJO_COPPER => {
            // Bajo : la barde d'un uma, couvre-chanfrein, encolure et caparacon, lacee de cordons rouges.
            let plate = match id {
                BAJO_LEATHER => mp(0xA8643A, Pat::Speck),
                BAJO_IRON => STEEL,
                BAJO_GOLD => GOLD,
                BAJO_DIAMOND => mp(0x6FE3E0, Pat::Metal),
                BAJO_COPPER => mp(0xE07A4E, Pat::Metal),
                _ => mp(0x4C62A0, Pat::Metal),
            };
            k.b([-1.6, 5.6, 0.0], [10.4, 7.2, 0.8], plate);
            k.seg([3.0, 7.6], [5.6, 12.6], 3.6, 0.8, plate);
            k.r([6.4, 13.4, 0.0], [3.4, 4.6, 0.8], plate, [0.0, 0.0, -30.0]);
            k.b([-1.6, 5.6, 0.3], [10.6, 0.8, 0.6], RED);
            k.b([-1.6, 2.0, 0.3], [10.6, 0.8, 0.6], RED);
            for x in [-5.6, -1.6, 2.4] {
                k.b([x, 5.6, 0.45], [1.0, 1.0, 0.5], GOLD);
            }
        }
        TSUNA => {
            // Une corde de chanvre lovee en deux tours, liee de deux brins sombres, et le bout qui pend, noue en
            // boucle d'attache.
            let hemp = mp(0xB48A50, Pat::Grain);
            let dark = mp(0x7E5A30, Pat::Grain);
            for (r, cx, cy, mat) in [(5.4, 0.0, 9.0, hemp), (4.1, 0.4, 9.3, dark)] {
                for i in 0..12 {
                    let (a0, a1) = (i as f32 * std::f32::consts::TAU / 12.0, (i + 1) as f32 * std::f32::consts::TAU / 12.0);
                    k.seg([cx + r * a0.cos(), cy + r * a0.sin()], [cx + r * a1.cos(), cy + r * a1.sin()], 1.4, 1.4, mat);
                }
            }
            k.b([-5.4, 9.0, 0.0], [2.0, 2.6, 2.0], dark);
            k.b([5.4, 9.0, 0.0], [2.0, 2.6, 2.0], dark);
            k.seg([3.8, 5.2], [5.2, 1.8], 1.2, 1.2, hemp);
            k.b([5.4, 1.4, 0.0], [2.4, 1.4, 1.8], dark);
        }
        DAIKON_STICK => {
            // La canne de bambou, et au bout de la ligne un daikon qui balance.
            k.b([0.0, 4.4, 0.0], [1.0, 8.4, 1.0], BAMBOO);
            k.b([0.0, 12.0, 0.0], [0.7, 7.4, 0.7], BAMBOO);
            k.b([0.0, 1.9, 0.0], [1.4, 3.4, 1.4], ma(0x3A2A22, 0xECE2C6, Pat::Wrap));
            k.b([0.0, 0.3, 0.0], [1.5, 0.6, 1.5], GOLD);
            k.seg([0.2, 15.5], [4.6, 10.4], 0.5, 0.5, m(0xECE2C6));
            let w = ma(0xF4F0E4, 0xD8D2C4, Pat::Bands);
            k.r([4.9, 8.2, 0.0], [2.6, 3.4, 2.6], w, [0.0, 0.0, -18.0]);
            k.r([5.5, 5.8, 0.0], [1.6, 2.2, 1.6], w, [0.0, 0.0, -18.0]);
            k.r([4.4, 10.2, 0.0], [2.2, 1.0, 2.2], m(0x7CB45A), [0.0, 0.0, -18.0]);
        }
        REISHI_STICK => {
            // La canne de bambou, et au bout de la ligne un reishi de Yomi, chapeau rouge laque.
            k.b([0.0, 4.4, 0.0], [1.0, 8.4, 1.0], BAMBOO);
            k.b([0.0, 12.0, 0.0], [0.7, 7.4, 0.7], BAMBOO);
            k.b([0.0, 1.9, 0.0], [1.4, 3.4, 1.4], ma(0x3A2A22, 0xECE2C6, Pat::Wrap));
            k.b([0.0, 0.3, 0.0], [1.5, 0.6, 1.5], GOLD);
            k.seg([0.2, 15.5], [4.6, 10.4], 0.5, 0.5, m(0xECE2C6));
            k.r([4.8, 7.4, 0.0], [0.8, 2.4, 0.8], m(0xE8D8B0), [0.0, 0.0, -18.0]);
            k.r([4.4, 9.4, 0.0], [3.0, 1.0, 3.0], ma(0xB8281E, 0x7A1410, Pat::Bands), [0.0, 0.0, -18.0]);
            k.r([4.3, 10.2, 0.0], [2.0, 0.6, 2.0], m(0xD24A2E), [0.0, 0.0, -18.0]);
        }
        FISHING_ROD => {
            k.b([0.0, 4.4, 0.0], [1.0, 8.4, 1.0], BAMBOO);
            k.b([0.0, 12.0, 0.0], [0.7, 7.4, 0.7], BAMBOO);
            k.b([0.0, 1.9, 0.0], [1.4, 3.4, 1.4], ma(0x3A2A22, 0xECE2C6, Pat::Wrap));
            k.b([0.0, 0.3, 0.0], [1.5, 0.6, 1.5], GOLD);
            k.seg([0.2, 15.5], [4.6, 8.8], 0.5, 0.5, m(0xECE2C6));
            k.r([4.9, 7.6, 0.0], [1.4, 1.6, 1.4], RED, [0.0, 0.0, -24.0]);
            k.r([4.5, 6.6, 0.0], [1.2, 0.7, 1.2], WHITE, [0.0, 0.0, -24.0]);
            k.r([4.1, 5.6, 0.0], [0.5, 1.2, 0.5], STEEL, [0.0, 0.0, -24.0]);
        }
        INK_SAC | GLOW_INK => {
            // Une poche d'encre : une outre sombre et luisante, nouee en haut. Celle du hotaru-ika, le calmar
            // luciole, est turquoise et semee de points de lumiere.
            let glow = id == GLOW_INK;
            let (body, shade, shine) = if glow { (m(0x1C7A80), m(0x135560), m(0x8CF6DC)) } else { (m(0x262432), m(0x16151E), m(0x5E5C78)) };
            k.b([0.0, 4.6, 0.0], [7.4, 5.6, 4.4], body);
            k.b([0.0, 1.6, 0.0], [5.4, 1.2, 3.6], shade);
            k.b([0.0, 8.0, 0.0], [5.2, 1.6, 3.6], body);
            k.b([0.0, 9.4, 0.0], [2.2, 1.4, 2.0], shade);
            k.r([0.8, 10.8, 0.0], [3.2, 1.0, 1.6], body, [0.0, 0.0, 18.0]);
            k.b([-1.8, 6.0, 2.25], [1.4, 2.0, 0.2], shine);
            if glow {
                k.b([1.8, 3.8, 2.25], [1.0, 1.0, 0.2], shine);
                k.b([2.2, 6.8, 2.25], [0.8, 0.8, 0.2], shine);
                k.b([-0.4, 2.8, 2.25], [0.8, 0.8, 0.2], shine);
            }
        }
        KAKAO_MAME => {
            // Deux feves de kakao brunes, ovales, fendues d'une raie claire.
            let (bean, seam) = (ma(0x6B3A1E, 0x8A5230, Pat::Dots), m(0xB07A4A));
            for (x, z, a) in [(-1.6, 0.4, 20.0), (1.6, -0.4, -25.0)] {
                k.r([x, 2.0, z], [2.8, 2.4, 4.4], bean, [0.0, a, 0.0]);
                k.r([x, 3.25, z], [0.5, 0.2, 3.6], seam, [0.0, a, 0.0]);
            }
        }
        KUKKI => {
            // Un biscuit rond et dore, pique d'eclats de kakao.
            k.disc([0.0, 0.8, 0.0], 9.0, 1.6, ma(0xD8A060, 0xE8BC7A, Pat::Dots));
            for (x, z) in [(-2.0, -1.2), (1.6, -2.2), (0.4, 1.6), (-2.6, 2.0), (2.8, 1.2)] {
                k.b([x, 1.7, z], [1.2, 0.4, 1.2], m(0x4A2814));
            }
        }
        KABU_ITEM => {
            // Le kabu rouge : une racine ronde, pourpre, effilee en bas, coiffee d'une touffe de feuilles.
            let (root, tip) = (ma(0x9A1E3E, 0xC8506A, Pat::Bands), m(0x7A1430));
            for (y, w) in [(2.4, 6.2), (4.4, 7.4), (6.4, 6.8), (7.9, 4.6)] {
                k.b([0.0, y, 0.0], [w, 2.2, w], root);
            }
            k.b([0.0, 0.9, 0.0], [2.4, 1.2, 2.4], tip);
            k.seg([0.0, -0.4], [0.0, 1.0], 0.6, 0.5, tip);
            k.seg([0.0, 8.6], [-2.8, 14.6], 1.6, 0.7, LEAF);
            k.seg([0.0, 8.6], [0.4, 15.6], 1.6, 0.7, LEAF);
            k.seg([0.0, 8.6], [3.0, 14.2], 1.6, 0.7, LEAF);
            k.seg([0.0, 8.6], [0.0, 12.0], 0.5, 0.4, m(0xA8324A));
        }
        KABU_SEEDS => grains(k, [1.6, 1.2, 1.6], mp(0x7A4A3A, Pat::Speck)),
        // La tranche de suika : l'ecorce verte rayee, la chair rouge piquee de pepins noirs.
        SUIKA_SLICE => {
            k.line(&[[-6.0, 8.6], [-4.8, 4.2], [-2.0, 1.8], [2.0, 1.8], [4.8, 4.2], [6.0, 8.6]], 1.2, 3.2, ma(0x2E6A30, 0x14301A, Pat::Bands));
            k.line(&[[-4.5, 8.6], [-3.5, 5.2], [-1.4, 3.5], [1.4, 3.5], [3.5, 5.2], [4.5, 8.6]], 2.0, 2.9, mp(0xE83A4A, Pat::Plain));
            k.line(&[[-2.6, 8.4], [-1.8, 6.4], [0.0, 5.6], [1.8, 6.4], [2.6, 8.4]], 1.1, 2.4, mp(0xF2606A, Pat::Plain));
            for (x, y) in [(-2.4, 6.0), (0.0, 7.4), (2.4, 6.0), (-1.2, 4.6), (1.2, 4.6)] {
                k.b([x, y, 1.5], [0.7, 1.0, 0.3], m(0x1A1414));
            }
        }
        SUIKA_SEEDS => grains(k, [1.6, 0.6, 1.1], m(0x1E1A18)),
        // Les graines de kagaribibana : des grains allonges, bruns, a pointe orange.
        KAGARI_TANE => grains(k, [1.0, 0.9, 2.2], ma(0x6A3A1E, 0xE0783A, Pat::Bands)),
        UTSUBO_SAYA => {
            // La cosse d'utsubokazura : une gousse renflee vert d'eau, striee, sa queue brune.
            k.r([0.0, 2.2, 0.0], [4.4, 4.0, 9.0], ma(0x3AA0B0, 0x2A7A8A, Pat::Bands), [0.0, 30.0, 0.0]);
            k.r([0.0, 4.0, 0.0], [2.0, 0.6, 7.0], m(0x9AE4E8), [0.0, 30.0, 0.0]);
            k.seg([2.0, 2.0], [4.2, 4.8], 0.7, 0.5, m(0x6A4A2A));
        }
        KOKEMOMO_MI => {
            // Une grappe de baies de kokemomo, rouges et luisantes, sur un brin aux petites feuilles.
            k.seg([0.0, 1.0], [0.0, 9.6], 0.6, 0.5, m(0x5E3A26));
            k.seg([0.0, 8.0], [-3.0, 11.0], 1.4, 0.5, LEAF);
            k.seg([0.0, 6.4], [3.0, 9.0], 1.4, 0.5, LEAF);
            for (x, y, z) in [(-1.8, 3.4, 0.6), (1.6, 3.0, -0.4), (0.0, 5.0, 1.0), (-0.6, 2.0, -1.2), (2.2, 5.4, 0.8), (-2.4, 5.6, -0.6)] {
                k.ball([x, y, z], 1.5, ma(0xD8283A, 0xF0606A, Pat::Dots));
            }
        }
        KABOCHA_PAI => {
            // La tarte au kabocha : une croute doree, une creme orange, une feuille de kabocha en pate sur le dessus.
            k.disc([0.0, 1.2, 0.0], 11.0, 2.4, ma(0xC8843A, 0xE8B06A, Pat::Dots));
            k.disc([0.0, 2.6, 0.0], 9.0, 0.6, ma(0xE8862A, 0xF0A040, Pat::Plain));
            k.b([1.6, 3.1, -1.2], [2.6, 0.4, 1.6], m(0xE8B06A));
            k.b([-1.8, 3.1, 1.4], [2.0, 0.4, 1.2], m(0xE8B06A));
        }
        KABU_JIRU => {
            // Un bol laque, un bouillon rouge sombre, des des de kabu et une pointe de creme.
            let y = bowl(k, m(0x5E3A26), m(0x2C2A36));
            k.disc([0.0, y, 0.0], 8.8, 0.6, ma(0x8A1A34, 0xA8324A, Pat::Dots));
            for (x, z) in [(-1.8, -1.0), (1.6, 1.4), (1.0, -2.0), (-1.0, 2.0)] {
                k.b([x, y + 0.5, z], [1.4, 0.8, 1.4], m(0xC8506A));
            }
            k.b([0.2, y + 0.4, 0.0], [1.8, 0.4, 1.6], m(0xF2EEE4));
        }
        SOJA_NOIRCI => {
            // Le soja noirci : une gousse vert-de-gris, tachee de noir, ses graines gonflees et livides.
            let (pod, rot) = (ma(0x6A7A4A, 0x2A2E22, Pat::Speck), m(0x1E2018));
            k.r([0.0, 1.6, 0.0], [10.4, 3.0, 3.6], pod, [0.0, 25.0, 0.0]);
            for (x, z) in [(-3.0, 1.4), (0.0, 0.0), (3.0, -1.4)] {
                k.r([x, 3.2, z], [2.4, 1.0, 2.6], m(0x8A9A5A), [0.0, 25.0, 0.0]);
            }
            k.b([-1.4, 3.3, 0.8], [1.2, 0.5, 1.0], rot);
            k.b([2.0, 3.3, -0.6], [1.0, 0.5, 1.2], rot);
        }
        TAMA_GABARIT => {
            // Le gabarit du tamahagane : une plaque d'acier noirci aux coins rives, un liseré d'or, et au milieu la
            // lame de tamahagane en relief, rouge sombre, son fil clair.
            let (plate, rim, gold, steel, edge) = (ma(0x2E2C34, 0x24222A, Pat::Speck), m(0x1A181E), m(0xC8A040), m(0x6A2A2E), m(0xE8D8D0));
            k.b([0.0, 1.0, 0.0], [11.0, 1.6, 11.0], plate);
            k.b([0.0, 1.9, 0.0], [11.2, 0.3, 0.8], rim);
            for (x, z) in [(-4.6, -4.6), (4.6, -4.6), (-4.6, 4.6), (4.6, 4.6)] {
                k.b([x, 2.0, z], [1.0, 0.5, 1.0], gold);
            }
            k.b([0.0, 2.0, -4.8], [8.0, 0.3, 0.5], gold);
            k.b([0.0, 2.0, 4.8], [8.0, 0.3, 0.5], gold);
            k.r([0.0, 2.3, 0.0], [1.8, 0.8, 7.6], steel, [0.0, 45.0, 0.0]);
            k.r([0.5, 2.8, -0.5], [0.4, 0.3, 6.4], edge, [0.0, 45.0, 0.0]);
            k.r([-2.4, 2.3, 2.4], [2.6, 0.9, 0.9], gold, [0.0, 45.0, 0.0]);
        }
        KAWARA_HEN => {
            // Une tuile kawara cuite : gris argent, bombee comme une tuile de toit, son bord roule plus sombre.
            let (clay, edge, shine) = (ma(0x6E7480, 0x5A6070, Pat::Dots), m(0x3E4450), m(0xA8B0BE));
            k.b([0.0, 2.0, 0.0], [10.0, 3.0, 5.4], clay);
            k.b([0.0, 3.8, 0.0], [10.0, 0.8, 3.0], clay);
            k.b([4.6, 2.2, 0.0], [1.2, 3.6, 5.8], edge);
            k.b([-1.6, 4.3, -0.4], [4.0, 0.3, 1.0], shine);
        }
        KURO_HEN => {
            // Un kuro-renga : une brique noire de Yomi, grenue, ses aretes rougeoyant encore de la cuisson.
            let (brick, edge, glint) = (ma(0x2C2026, 0x1E161C, Pat::Dots), m(0x5A2024), m(0x6A5460));
            k.b([0.0, 2.0, 0.0], [10.0, 3.6, 5.0], brick);
            k.b([0.0, 0.4, 0.0], [10.4, 0.6, 5.4], edge);
            k.b([-2.2, 3.9, -1.0], [3.0, 0.3, 1.2], glint);
        }
        REISEKI => {
            // Le cristal reiseki : une pierre d'ame violette dans deux cadres de verre croises, sur son socle sombre.
            let (core, glass, frame, base) = (m(0xC070F0), m(0xE8D8FF), m(0x8A60C8), m(0x2A2230));
            k.b([0.0, 1.0, 0.0], [8.0, 2.0, 8.0], base);
            k.b([0.0, 7.0, 0.0], [4.0, 4.0, 4.0], core);
            k.b([0.0, 7.0, 0.0], [7.0, 7.0, 1.0], glass);
            k.b([0.0, 7.0, 0.0], [1.0, 7.0, 7.0], glass);
            k.b([0.0, 10.8, 0.0], [7.0, 0.6, 7.0], frame);
            k.b([0.0, 3.2, 0.0], [7.0, 0.6, 7.0], frame);
        }
        OROCHI_HOSHI => {
            // L'etoile d'Orochi : quatre branches d'un blanc d'ivoire dore, son coeur rouge sang.
            let (ray, core, tip) = (ma(0xF4ECD0, 0xE0D0A0, Pat::Dots), m(0xC81838), m(0xFFF8E8));
            k.b([0.0, 7.0, 0.0], [3.0, 13.0, 3.0], ray);
            k.b([0.0, 7.0, 0.0], [13.0, 3.0, 3.0], ray);
            k.b([0.0, 7.0, 0.0], [3.0, 3.0, 9.0], ray);
            k.b([0.0, 7.0, 0.0], [7.0, 7.0, 4.0], ray);
            k.b([0.0, 7.0, 0.0], [4.6, 4.6, 4.6], core);
            for (x, y) in [(0.0, 13.2), (0.0, 0.8), (-6.2, 7.0), (6.2, 7.0)] {
                k.b([x, y, 0.0], [1.4, 1.4, 1.4], tip);
            }
        }
        YAKI_MOMO => {
            // La peche grillee : la peche celeste eclatee au four, sa chair mauve ouverte en fleur, ses bords dores.
            let (flesh, skin, crust) = (ma(0xC898D8, 0xA876BC, Pat::Dots), m(0xE8B8C8), m(0xC89048));
            k.ball([0.0, 4.4, 0.0], 4.0, flesh);
            for (x, z) in [(-3.0, 0.0), (3.0, 0.0), (0.0, -3.0), (0.0, 3.0)] {
                k.b([x, 6.4, z], [2.6, 2.2, 2.6], skin);
            }
            k.b([0.0, 1.0, 0.0], [5.0, 1.0, 5.0], crust);
            k.b([0.0, 8.6, 0.0], [2.0, 1.0, 2.0], crust);
        }
        HANABI => {
            // La fusee hanabi : un tube de washi rouge raye d'or, sa coiffe pointue, sa meche.
            let (paper, band, cap, fuse) = (ma(0xC8283A, 0xA01C2C, Pat::Bands), m(0xE8C050), m(0xF4E6C8), m(0x5A4630));
            k.b([0.0, 6.0, 0.0], [4.0, 9.0, 4.0], paper);
            k.b([0.0, 4.0, 0.0], [4.4, 1.0, 4.4], band);
            k.b([0.0, 8.4, 0.0], [4.4, 1.0, 4.4], band);
            k.b([0.0, 11.4, 0.0], [3.0, 1.8, 3.0], cap);
            k.b([0.0, 12.8, 0.0], [1.6, 1.2, 1.6], cap);
            k.b([0.0, 1.0, 0.0], [0.8, 2.0, 0.8], fuse);
        }
        HANABI_BOSHI => {
            // L'etoile de hanabi : une boule de poudre grise, piquetee d'eclats de couleur.
            let (powder, dot) = (ma(0x5A5A62, 0x45454C, Pat::Dots), mp(0xF0C048, Pat::Glow));
            k.ball([0.0, 4.6, 0.0], 4.2, powder);
            for (x, y, z) in [(-2.6, 6.0, 2.6), (2.4, 3.2, 2.8), (0.4, 7.6, -2.6), (-2.8, 2.6, -1.4)] {
                k.b([x, y, z], [1.4, 1.4, 1.4], dot);
            }
        }
        HOIBAN | TAMASHII_HOIBAN | WADOKEI => {
            // Un boitier rond pose a plat (son aiguille se dessine a part, selon ce qu'elle montre) : le hōi-ban de
            // laiton a face creme, la boussole des ames d'acier bleui a face nuit, le wadokei laque noir a face
            // d'ivoire, ses douze heures marquees.
            let (case, face, mark) = match id {
                TAMASHII_HOIBAN => (ma(0x2A4A58, 0x1E3844, Pat::Dots), m(0x14202A), mp(0x70F0E0, Pat::Glow)),
                WADOKEI => (m(0x2A1A14), m(0xF2E6C8), m(0xB0303A)),
                _ => (ma(0xC8A04A, 0xA8802E, Pat::Dots), m(0xF2E8D0), m(0x7A5A20)),
            };
            k.b([0.0, 1.0, 0.0], [11.0, 2.0, 7.0], case);
            k.b([0.0, 1.0, 0.0], [7.0, 2.0, 11.0], case);
            k.b([0.0, 1.0, 0.0], [9.6, 2.0, 9.6], case);
            k.b([0.0, 2.1, 0.0], [8.0, 0.2, 6.0], face);
            k.b([0.0, 2.1, 0.0], [6.0, 0.2, 8.0], face);
            for (x, z) in [(0.0, 3.4), (3.4, 0.0), (0.0, -3.4), (-3.4, 0.0)] {
                k.b([x, 2.3, z], [0.8, 0.2, 0.8], mark);
            }
            if id == WADOKEI {
                // La moitie de la nuit, plus sombre ; l'anneau de suspension.
                k.b([0.0, 2.2, -1.6], [6.0, 0.1, 3.0], m(0x3A3050));
                k.b([0.0, 1.0, 6.0], [2.4, 1.0, 1.4], case);
            }
            k.b([0.0, 2.5, 0.0], [0.8, 0.4, 0.8], m(0x1C1820));
        }
        EZU | EZU_SHIRO => {
            // L'ezu : une feuille de washi bordee de bois clair ; vierge, une rose des vents a peine tracee ; dessine,
            // des terres vertes, une riviere bleue, un chemin, et la fleche de qui le tient.
            k.b([0.0, 8.0, 0.0], [13.0, 13.0, 0.3], m(0xA88A5A));
            k.b([0.0, 8.0, 0.1], [11.6, 11.6, 0.3], m(0xEDE2C4));
            if id == EZU_SHIRO {
                k.b([0.0, 8.0, 0.3], [0.5, 6.0, 0.06], m(0xC8B48C));
                k.b([0.0, 8.0, 0.3], [6.0, 0.5, 0.06], m(0xC8B48C));
                k.b([0.0, 10.6, 0.32], [0.9, 0.9, 0.06], m(0xB0303A));
            } else {
                for (x, y, w, h, c) in [(-2.8, 10.6, 5.0, 5.0, 0x7AA850), (2.6, 5.4, 5.6, 4.6, 0x8CB45C), (3.0, 11.0, 4.0, 3.2, 0x9C9C94), (-3.2, 4.8, 4.4, 4.0, 0xC8B878)] {
                    k.b([x, y, 0.3], [w, h, 0.06], m(c));
                }
                k.b([0.2, 8.0, 0.34], [1.4, 11.0, 0.06], m(0x4A80C8));
                k.b([0.0, 8.6, 0.38], [1.6, 1.6, 0.06], m(0xFFFFFF));
            }
        }
        TOMEGANE => {
            // La tōmegane : un tube de laiton cercle d'akagane, l'oculaire etroit, l'objectif de suishō.
            let (brass, copper, lens) = (ma(0xD0A848, 0xB08A30, Pat::Dots), m(0xC06A3A), mp(0xC8B0F0, Pat::Glow));
            k.r([0.0, 7.0, 0.0], [3.0, 12.0, 3.0], brass, [0.0, 0.0, 35.0]);
            k.r([0.0, 7.0, 0.0], [3.6, 1.2, 3.6], copper, [0.0, 0.0, 35.0]);
            k.r([-2.6, 10.7, 0.0], [3.8, 2.4, 3.8], copper, [0.0, 0.0, 35.0]);
            k.r([-3.3, 11.8, 0.0], [3.0, 0.4, 3.0], lens, [0.0, 0.0, 35.0]);
            k.r([3.0, 2.7, 0.0], [2.0, 2.4, 2.0], copper, [0.0, 0.0, 35.0]);
        }
        // L'iō : une motte de soufre jaune, grumeleuse, aux cristaux pales.
        IO => {
            let (body, glint) = (ma(0xE8C82A, 0xC8A418, Pat::Dots), mp(0xFFF2A0, Pat::Glow));
            k.b([0.0, 4.0, 0.0], [7.0, 5.0, 6.0], body);
            k.b([1.6, 7.4, 0.4], [4.0, 3.0, 4.0], body);
            k.b([-2.6, 6.2, -0.6], [2.4, 2.2, 2.6], body);
            k.b([1.2, 9.2, 2.0], [1.2, 1.0, 0.4], glint);
            k.b([-2.0, 5.0, 3.1], [1.4, 1.2, 0.2], glint);
        }
        SUISHO | HIBIKI => {
            // Un eclat de cristal : le suishō lilas et clair, le hibiki sombre ou luit une onde bleu-vert.
            let (body, glint) = if id == SUISHO { (ma(0xB898E8, 0x9C78D8, Pat::Dots), mp(0xF0E6FF, Pat::Glow)) } else { (ma(0x1E3A48, 0x14303C, Pat::Dots), mp(0x40E8D0, Pat::Glow)) };
            k.r([0.0, 5.0, 0.0], [3.0, 9.0, 3.0], body, [0.0, 0.0, 18.0]);
            k.r([2.6, 3.4, 0.0], [2.2, 6.0, 2.2], body, [0.0, 0.0, -24.0]);
            k.r([-0.4, 6.2, 1.6], [0.8, 5.0, 0.4], glint, [0.0, 0.0, 18.0]);
        }
        HIDAMA => {
            // Le hidama : une boule de braise noire fendue de feu.
            let (coal, fire) = (ma(0x2A2020, 0x1C1414, Pat::Dots), mp(0xF07828, Pat::Glow));
            k.ball([0.0, 4.6, 0.0], 4.2, coal);
            k.b([0.0, 4.6, 0.0], [8.8, 1.0, 1.0], fire);
            k.b([0.0, 4.6, 0.0], [1.0, 8.8, 1.0], fire);
            k.b([0.0, 6.4, 0.0], [1.0, 1.0, 8.8], fire);
        }
        SAZAE_GARA => {
            // La coquille de sazae : une valve mauve nacree en spirale, cernee d'epines, son interieur pale.
            let (shell, spine, inner, tip) = (ma(0x9868AC, 0x845898, Pat::Dots), m(0x6A4280), m(0xEADCF0), m(0xC8A0DA));
            k.b([0.0, 3.0, 0.0], [10.0, 4.0, 10.0], shell);
            k.b([0.0, 5.4, 0.0], [7.0, 1.2, 7.0], shell);
            k.b([0.6, 6.6, 0.6], [4.4, 1.2, 4.4], tip);
            k.b([1.0, 7.6, 1.0], [2.0, 1.0, 2.0], shell);
            k.b([0.0, 1.2, 0.0], [8.0, 0.6, 8.0], inner);
            for x in [-5.6, 5.6] {
                k.b([x, 2.6, -2.5], [1.2, 1.2, 1.2], spine);
                k.b([x, 2.6, 2.5], [1.2, 1.2, 1.2], spine);
            }
            for z in [-5.6, 5.6] {
                k.b([0.0, 2.6, z], [1.2, 1.2, 1.2], spine);
            }
        }
        URUSHI_RENGA => {
            // Une brique de laque ambree, luisante, ses aretes plus sombres.
            let (lac, edge, shine) = (ma(0xC86A1A, 0xA8520E, Pat::Dots), m(0x7A3A0A), m(0xF0B048));
            k.b([0.0, 2.0, 0.0], [10.0, 3.6, 5.0], lac);
            k.b([0.0, 0.4, 0.0], [10.4, 0.6, 5.4], edge);
            k.b([-2.2, 3.9, -1.0], [3.0, 0.3, 1.2], shine);
        }
        HOZUKI_MI => {
            // Le fruit de hozuki : sa lanterne de papier orange, cotelee, pointue en bas, sur une queue verte.
            let (skin, rib, glow, stalk) = (m(0xF08A24), m(0xC8501A), m(0xFFE08A), m(0x4A7A2E));
            k.b([0.0, 6.2, 0.0], [6.6, 6.4, 6.6], skin);
            k.b([0.0, 10.0, 0.0], [4.6, 1.4, 4.6], skin);
            k.b([0.0, 2.6, 0.0], [4.4, 1.2, 4.4], rib);
            k.b([0.0, 1.6, 0.0], [1.6, 1.0, 1.6], rib);
            for x in [-1.7, 1.7] {
                k.b([x, 6.2, 3.35], [0.5, 6.0, 0.2], rib);
            }
            k.b([-0.2, 7.0, 3.4], [1.6, 2.2, 0.2], glow);
            k.b([0.0, 11.6, 0.0], [1.0, 2.0, 1.0], stalk);
            k.r([0.9, 12.8, 0.0], [2.6, 0.8, 0.8], stalk, [0.0, 0.0, -30.0]);
        }
        _ if shared::nobori::katagami(id).is_some() => katagami_model(k, shared::nobori::katagami(id).unwrap_or(0)),
        _ if shared::dyes::dye_color(id).is_some() => {
            // Une teinture : un petit tas de pigment dans une coupelle de terre (e-zara), comme chez le teinturier.
            let c = shared::dyes::RGB[shared::dyes::dye_color(id).unwrap_or(0) as usize];
            let dark = ((c >> 16 & 0xFF) * 3 / 4) << 16 | ((c >> 8 & 0xFF) * 3 / 4) << 8 | (c & 0xFF) * 3 / 4;
            let pigment = ma(c, dark, Pat::Dots);
            k.b([0.0, 1.2, 0.0], [6.4, 1.2, 6.4], m(0xB8946A));
            k.b([0.0, 2.6, 0.0], [7.0, 0.5, 7.0], m(0xD8BC92));
            k.r([0.0, 4.2, 0.0], [4.6, 1.8, 4.6], pigment, [0.0, 45.0, 0.0]);
            k.r([0.4, 6.4, -0.2], [2.6, 1.2, 2.6], pigment, [0.0, 20.0, 0.0]);
        }
        _ => {
            // Objet sans modele propre : un petit ballot de papier ficele.
            k.b([0.0, 3.0, 0.0], [7.0, 6.0, 7.0], PAPER);
            k.b([0.0, 3.0, 0.0], [7.3, 0.8, 7.3], RED);
            k.b([0.0, 3.0, 0.0], [0.8, 6.3, 7.3], RED);
        }
    }
    kit
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_item_falls_back_to_the_parcel() {
        let parcel = design(9999).v.len();
        for id in crate::items3d::ids() {
            let kit = design(id);
            // Le ballot de secours a trois pieces de papier : aucun vrai objet ne doit lui ressembler.
            let is_parcel = kit.v.len() == parcel && kit.v[0].s == glam::Vec3::new(7.0, 6.0, 7.0);
            assert!(!is_parcel, "{} n'a pas de modele", name(id));
        }
        assert_eq!(BAMBOO.pat, Pat::Bands);
    }
}
