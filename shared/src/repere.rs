//! G20 : la barre de repérage (le locator bar de Minecraft 26.3) et ses points de passage :
//! - chaque être vivant dont la portée d'émission (`waypoint_transmit_range`, 60 millions de blocs pour un joueur, 0
//!   pour une créature) dépasse zéro est un point de passage ; un joueur accroupi ou invisible n'émet plus
//!   (modificateurs −1 sur le total) ; un spectateur n'émet pas, mais reçoit tout ;
//! - un joueur voit les points de passage de sa dimension à moins de min(émission, réception), hors de lui-même et de
//!   ce qu'il chevauche, si la règle `barre_de_reperage` est active ;
//! - la barre (182 × 5) prend la place de celle de l'expérience, sauf pendant les 5 s qui suivent un gain
//!   d'expérience (et derrière la barre de saut d'une monture) ; chaque point s'y place selon l'angle de sa
//!   direction avec le regard, à ±60° (au-delà, il n'est pas montré), à angle × 173 / 120 pixels du milieu ;
//! - sa couleur : celle que `/repere` lui donne, sinon celle de son équipe, sinon une teinte tirée de son nom, à 90 %
//!   de clarté ; son style : « rond » (quatre tailles : sous 128 blocs, puis de plus en plus petit jusqu'à 332) ou
//!   « nœud » ; une flèche dit s'il est au-dessus ou au-dessous de l'écran.
use serde::{Deserialize, Serialize};

/// Le style d'un point de passage : ses noms (Minecraft, français) et ses distances (proche, lointaine).
pub const STYLES: [(&str, &str); 2] = [("default", "rond"), ("bowtie", "noeud")];
pub const NEAR: f32 = 128.0;
pub const FAR: f32 = 332.0;
/// Les images du style rond, du plus grand au plus petit.
pub const DOTS: usize = 4;
/// L'angle montré de part et d'autre du regard, la largeur de la barre, la taille d'un point.
pub const VISIBLE_DEGREES: f32 = 60.0;
pub const BAR_W: f32 = 182.0;
pub const DOT: f32 = 9.0;
/// Combien de ticks la barre d'expérience reprend la place après un gain.
pub const XP_TICKS: u32 = 100;

/// Ce que `/repere` change sur un point de passage (Waypoint.Icon) : sa couleur, son style.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Icon {
    pub color: Option<u32>,
    pub style: u8,
}

/// Un point de passage tel qu'un joueur le reçoit : de qui (joueur ou créature), où, sa couleur (RVB), son style.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Waypoint {
    pub id: u32,
    pub mob: bool,
    pub pos: [f32; 3],
    pub color: u32,
    pub style: u8,
}

/// Le hachage d'une chaîne à la manière de Java (String.hashCode).
pub fn java_hash(s: &str) -> i32 {
    s.encode_utf16().fold(0i32, |h, c| h.wrapping_mul(31).wrapping_add(c as i32))
}

/// La teinte d'un point sans couleur : celle du hachage de son nom, éclaircie à 90 % (ARGB.setBrightness).
pub fn color_of(name: &str) -> u32 {
    let c = java_hash(name) as u32 & 0xFF_FFFF;
    brightness(c, 0.9)
}

/// Donne à une couleur la clarté `v` en gardant sa teinte et sa saturation (TSV).
pub fn brightness(c: u32, v: f32) -> u32 {
    let (r, g, b) = ((c >> 16 & 255) as f32, (c >> 8 & 255) as f32, (c & 255) as f32);
    let max = r.max(g).max(b);
    if max <= 0.0 {
        let x = (v * 255.0 + 0.5) as u32;
        return x << 16 | x << 8 | x;
    }
    let k = v * 255.0 / max;
    let f = |x: f32| ((x * k + 0.5) as u32).min(255);
    f(r) << 16 | f(g) << 8 | f(b)
}

/// L'image d'un point selon sa distance (WaypointStyle.sprite) : 0 (le plus grand) sous 128 blocs, la dernière
/// au-delà de 332, entre les deux de 1 à la dernière.
pub fn sprite(style: u8, distance: f32) -> usize {
    if style != 0 {
        return 0;
    }
    if distance < NEAR {
        return 0;
    }
    if distance >= FAR {
        return DOTS - 1;
    }
    let t = (distance - NEAR) / (FAR - NEAR);
    // Mth.lerpInt : 1 + plancher(t × (dernière − 1)).
    1 + (t * (DOTS - 2) as f32).floor() as usize
}

/// Où se place un point sur la barre, en pixels depuis son milieu, pour un angle (en degrés, positif à droite du
/// regard) ; rien hors de ±60°.
pub fn bar_x(angle: f32) -> Option<f32> {
    (angle > -VISIBLE_DEGREES && angle <= VISIBLE_DEGREES).then(|| (angle * 173.0 / 2.0 / VISIBLE_DEGREES).floor())
}

/// Un nom de style : celui de Minecraft (avec ou sans `minecraft:`) ou le français.
pub fn style_of(word: &str) -> Option<u8> {
    let w = word.strip_prefix("minecraft:").unwrap_or(word);
    STYLES.iter().position(|s| s.0 == w || s.1 == w).map(|k| k as u8)
}

/// Une couleur nommée (anglais ou français, celles des équipes) en RVB ; le noir est adouci (0x303030), comme le
/// point d'un joueur d'équipe noire.
pub fn named_rgb(word: &str) -> Option<u32> {
    let k = crate::texte::COLORS.iter().position(|c| c.0 == word || c.1 == word)?;
    Some(if k == 0 { 0x30_3030 } else { rgb_of(crate::texte::COLORS[k].2) })
}

/// La couleur d'une équipe d'après son code (`§` et un chiffre hexadécimal), le noir adouci.
pub fn team_rgb(code: &str) -> Option<u32> {
    let k = code.strip_prefix('§')?.chars().next()?.to_digit(16)? as usize;
    Some(if k == 0 { 0x30_3030 } else { rgb_of(crate::texte::COLORS.get(k)?.2) })
}

fn rgb_of(c: [f32; 3]) -> u32 {
    let f = |x: f32| (x * 255.0).round() as u32;
    f(c[0]) << 16 | f(c[1]) << 8 | f(c[2])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_locator_bar_places_and_paints() {
        assert_eq!(java_hash("Ren"), 82_043);
        assert_eq!(java_hash(""), 0);
        // La clarte a 90 % : le plus fort canal vaut 230.
        assert_eq!(brightness(0xFF_0000, 0.9) >> 16, 230);
        assert_eq!(brightness(0, 0.9), 0xE6_E6E6);
        let c = color_of("Ren");
        assert_eq!([(c >> 16) & 255, (c >> 8) & 255, c & 255].into_iter().max(), Some(230));
        assert_eq!(sprite(0, 10.0), 0);
        assert_eq!(sprite(0, 200.0), 1);
        assert_eq!(sprite(0, 300.0), 2);
        assert_eq!(sprite(0, 400.0), 3);
        assert_eq!(sprite(1, 400.0), 0);
        assert_eq!(bar_x(0.0), Some(0.0));
        assert_eq!(bar_x(60.0), Some(86.0));
        assert_eq!(bar_x(-60.0), None);
        assert_eq!(bar_x(61.0), None);
        assert_eq!(style_of("minecraft:bowtie"), Some(1));
        assert_eq!(style_of("rond"), Some(0));
        assert_eq!(named_rgb("rouge"), Some(0xFF_5555));
        assert_eq!(named_rgb("black"), Some(0x30_3030));
        assert_eq!(team_rgb("§c"), Some(0xFF_5555));
    }
}
