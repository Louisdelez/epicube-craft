//! Les panneaux kanban et les ema : leur dessin dans le monde, texte compris, et l'ecran ou on les ecrit.
//!
//! Comme la banniere, le panneau n'est pas dans le maillage du chunk : on le dessine a chaque image (dans
//! Minecraft, c'est le rendu de l'entite de bloc : SignRenderer, HangingSignRenderer). La planche du kanban prend
//! les planches de son essence, son pied et l'ema le bois nu ; les lettres sont celles de la police du jeu, posees
//! a plat sur la face que l'on regarde. Les regles (lignes, couleurs, sens) sont dans `shared::kanban`.
use crate::atlas::{self, glyph};
use crate::gfx::Vtx;
use crate::ui::Ui;
use crate::{push_box, Input, Tex};
use glam::Vec3;
use shared::blocks::B;
use shared::kanban::{self as rules, Sign, LINES};
use shared::woods;
use winit::keyboard::KeyCode;

/// Un seizieme de bloc.
const PX: f32 = 1.0 / 16.0;
/// Le fer sombre des chaines d'un ema.
const CHAIN: [u8; 4] = [58, 60, 74, 255];
/// Jusqu'ou l'on lit un panneau, et jusqu'ou le texte qui luit garde son lisere (SignRenderer : 64 blocs pour
/// l'entite de bloc, 16 pour le lisere, que l'encre noire garde toujours).
pub const READ: f32 = 64.0;
const OUTLINE: f32 = 16.0;

/// La largeur d'un texte, en points de police (chaque lettre avec son point d'espace).
pub fn width(text: &str) -> f32 {
    text.chars().map(|c| glyph(c).adv).sum()
}

/// Ce qu'une ligne peut porter : 90 points sur le kanban, 60 sur l'ema.
pub fn max_width(b: B) -> f32 {
    if woods::is_ema(b) {
        rules::EMA_WIDTH
    } else {
        rules::WIDTH
    }
}

/// Les six faces d'une boite de `sx` x `sy` x `sz` seiziemes, decoupees dans une tuile a partir de (`x0`, `y0`) :
/// chaque face prend la part de tuile qu'elle couvre, a peine rentree pour ne pas mordre sur ses voisines.
fn faces(tile: shared::items::Id, x0: f32, y0: f32, sx: f32, sy: f32, sz: f32) -> [[f32; 4]; 6] {
    let (u, v) = atlas::tile_uv(tile);
    let rect = |w: f32, h: f32| {
        let (ex, ey) = (0.2f32.min(w * 0.25), 0.2f32.min(h * 0.25));
        [u + (x0 + ex) / 512.0, v + (y0 + ey) / 512.0, u + (x0 + w - ex) / 512.0, v + (y0 + h - ey) / 512.0]
    };
    [rect(sz, sy), rect(sz, sy), rect(sx, sz), rect(sx, sz), rect(sx, sy), rect(sx, sy)]
}

/// Ou se tient la planche d'un panneau, dans le repere de sa case (x a droite, y en haut, z vers sa face de
/// devant, l'origine au milieu du sol de la case) : son centre et ses demi-dimensions.
fn board(b: B) -> (Vec3, Vec3) {
    match woods::form(b) {
        Some(woods::WALL_SIGN) => (Vec3::new(0.0, 0.53125, -0.5 + 1.0 / 24.0), Vec3::new(0.5, 0.25, 1.0 / 24.0)),
        Some(woods::EMA | woods::WALL_EMA) => (Vec3::new(0.0, 5.0 * PX, 0.0), Vec3::new(7.0 * PX, 5.0 * PX, PX)),
        _ => (Vec3::new(0.0, 7.0 / 12.0 + 0.25, 0.0), Vec3::new(0.5, 0.25, 1.0 / 24.0)),
    }
}

/// Les lettres d'une face, posees sur la planche : `right` et `up` sont les axes de la face, `origin` le milieu de
/// la planche sur cette face. Le texte qui luit se dessine sans ombre du monde, borde de sa couleur sombre quand
/// `outlined` le demande.
#[allow(clippy::too_many_arguments)]
fn push_text(out: &mut Vec<Vtx>, origin: Vec3, right: Vec3, up: Vec3, normal: Vec3, side: &rules::Side, point: f32, line: f32, outlined: bool, light: [u8; 4]) {
    let rgb = |c: u32| [(c >> 16) as u8, (c >> 8) as u8, c as u8, 255];
    let dark = rgb(rules::dark_rgb(side.color, side.glow));
    let (ink, light) = if side.glow { (rgb(rules::ink_rgb(side.color)), [0, 0, 255, 0]) } else { (dark, light) };
    // Les quatre lignes, centrees sur la planche : huit points de lettres, puis l'interligne.
    let top = (3.0 * line + 8.0) / 2.0;
    let mut pass = |dx: f32, dy: f32, lift: f32, color: [u8; 4]| {
        for (k, text) in side.lines.iter().enumerate() {
            let mut pen = -width(text) / 2.0 + dx;
            for ch in text.chars() {
                let g = glyph(ch);
                if g.w > 0.5 && ch != ' ' {
                    let (x0, y0) = (pen + g.ox, top - k as f32 * line - g.oy + dy);
                    let at = |x: f32, y: f32| (origin + right * (x * point) + up * (y * point) + normal * lift).to_array();
                    let corners = [(at(x0, y0 - g.h), [g.uv[0], g.uv[3]]), (at(x0 + g.w, y0 - g.h), [g.uv[2], g.uv[3]]), (at(x0 + g.w, y0), [g.uv[2], g.uv[1]]), (at(x0, y0), [g.uv[0], g.uv[1]])];
                    for i in [0, 1, 2, 0, 2, 3] {
                        out.push(Vtx { pos: corners[i].0, uv: corners[i].1, color, light, tint: crate::gfx::NO_TINT });
                    }
                }
                pen += g.adv;
            }
        }
    };
    if side.glow && outlined {
        for (dx, dy) in [(-1.0, -1.0), (0.0, -1.0), (1.0, -1.0), (-1.0, 0.0), (1.0, 0.0), (-1.0, 1.0), (0.0, 1.0), (1.0, 1.0)] {
            pass(dx, dy, 0.002, dark);
        }
    }
    pass(0.0, 0.0, 0.003, ink);
}

/// Un panneau pose en `at` (le milieu du sol de sa case) : sa planche, son pied, ses chaines ou sa potence, et, si
/// `sign` le donne, le texte de la face tournee vers `eye` (une face ne se lit que de son cote).
pub fn push_sign(out: &mut Vec<Vtx>, at: Vec3, b: B, m: u8, sign: Option<&Sign>, eye: Vec3, light: [u8; 4]) {
    let Some((form, essence)) = woods::of(b) else { return };
    let basis = crate::yaw_basis(rules::yaw(b, m) as f32);
    let white = [255u8; 4];
    let planks = woods::tile_of(essence, woods::T_PLANKS);
    let bare = woods::tile_of(essence, woods::T_STRIPPED);
    let (center, half) = board(b);
    let ema = woods::is_ema(b);
    if ema {
        push_box(out, at, basis, center, half, white, Tex::Faces(&faces(bare, 1.0, 3.0, 14.0, 10.0, 2.0)), light);
        // La potence, d'un bord a l'autre de la case, et les chaines qui en descendent ; pendu, les chaines montent
        // au bloc du dessus, droites ou jointes au milieu.
        let top = if form == woods::WALL_EMA {
            push_box(out, at, basis, Vec3::new(0.0, 15.0 * PX, 0.0), Vec3::new(0.5, PX, 2.0 * PX), white, Tex::Faces(&faces(planks, 0.0, 6.0, 16.0, 2.0, 4.0)), light);
            14.0 * PX
        } else {
            1.0
        };
        if form == woods::EMA && m & woods::EMA_MIDDLE != 0 {
            for side in [-1.0f32, 1.0] {
                let (dx, dy) = (-side * 5.0 * PX, top - 10.0 * PX);
                let len = (dx * dx + dy * dy).sqrt();
                let along = (basis[0] * dx + basis[1] * dy) / len;
                let across = basis[0] * (dy / len) - basis[1] * (dx / len);
                let foot = at + basis[0] * (side * 5.0 * PX) + basis[1] * (10.0 * PX);
                push_box(out, foot, [across, along, basis[2]], Vec3::new(0.0, len / 2.0, 0.0), Vec3::new(0.5 * PX, len / 2.0, 0.5 * PX), CHAIN, Tex::Flat, light);
            }
        } else {
            for side in [-1.0f32, 1.0] {
                let mid = (top + 10.0 * PX) / 2.0;
                push_box(out, at, basis, Vec3::new(side * 5.0 * PX, mid, 0.0), Vec3::new(0.5 * PX, mid - 10.0 * PX, 0.5 * PX), CHAIN, Tex::Flat, light);
            }
        }
    } else {
        push_box(out, at, basis, center, half, white, Tex::Faces(&faces(planks, 0.0, 4.0, 16.0, 8.0, 1.5)), light);
        if form == woods::SIGN {
            push_box(out, at, basis, Vec3::new(0.0, 7.0 / 24.0, 0.0), Vec3::new(1.0 / 24.0, 7.0 / 24.0, 1.0 / 24.0), white, Tex::Faces(&faces(bare, 7.0, 1.0, 1.5, 14.0, 1.5)), light);
        }
    }
    let Some(sign) = sign else { return };
    let (point, line) = if ema { (rules::EMA_POINT, rules::EMA_LINE) } else { (rules::POINT, rules::LINE) };
    let middle = at + basis[0] * center.x + basis[1] * center.y + basis[2] * center.z;
    let near = eye.distance_squared(middle) < OUTLINE * OUTLINE;
    // Le devant, puis le derriere (que le kanban plaque a son mur ne montre pas).
    for (k, side) in sign.sides.iter().enumerate() {
        if !side.written() || (k == 1 && form == woods::WALL_SIGN) {
            continue;
        }
        let turn = if k == 0 { 1.0 } else { -1.0 };
        let normal = basis[2] * turn;
        let face = middle + normal * half.z;
        if (eye - face).dot(normal) <= 0.0 {
            continue;
        }
        push_text(out, face, basis[0] * turn, basis[1], normal, side, point, line, near || side.color == shared::dyes::BLACK, light);
    }
}

/// Ce qui, dans `push_sign`, depend de la camera : les faces qui se lisent (bits 1 et 2) et le contour de pres
/// (bit 4). Tant que cela ne change pas, le panneau deja construit resert (n° 61 de l'audit).
pub fn view_key(at: Vec3, b: B, m: u8, eye: Vec3) -> u8 {
    if woods::of(b).is_none() {
        return 0;
    }
    let basis = crate::yaw_basis(rules::yaw(b, m) as f32);
    let (center, half) = board(b);
    let middle = at + basis[0] * center.x + basis[1] * center.y + basis[2] * center.z;
    let mut k = if eye.distance_squared(middle) < OUTLINE * OUTLINE { 4 } else { 0 };
    for (i, turn) in [1.0f32, -1.0].into_iter().enumerate() {
        let normal = basis[2] * turn;
        if (eye - (middle + normal * half.z)).dot(normal) > 0.0 {
            k |= 1 << i;
        }
    }
    k
}

/// L'ecran ou l'on ecrit une face d'un panneau : quatre lignes, que le clavier remplit l'une apres l'autre.
pub struct Editor {
    /// La case du panneau (dans le repere du client) et la face qu'on ecrit.
    pub pos: [i32; 3],
    pub back: bool,
    pub block: B,
    pub lines: [String; LINES],
    pub line: usize,
    /// L'encre de la face, pour la montrer telle qu'elle sera.
    pub color: u8,
    pub glow: bool,
}

impl Editor {
    /// Ouvre l'ecran sur la face `back` du panneau `block`, avec ce qu'elle porte deja.
    pub fn open(pos: [i32; 3], back: bool, block: B, sign: &Sign) -> Editor {
        let side = &sign.sides[back as usize];
        Editor { pos, back, block, lines: side.lines.clone(), line: 0, color: side.color, glow: side.glow }
    }

    /// Le clavier : les lettres vont a la ligne courante tant qu'elle tient sur la planche, Entree et les fleches
    /// changent de ligne, Echap termine. Vrai quand le joueur a fini.
    pub fn keys(&mut self, inp: &Input) -> bool {
        for k in &inp.pressed {
            match k {
                KeyCode::Escape => return true,
                KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::ArrowDown => self.line = (self.line + 1) % LINES,
                KeyCode::ArrowUp => self.line = (self.line + LINES - 1) % LINES,
                _ => {}
            }
        }
        let max = max_width(self.block);
        let line = &mut self.lines[self.line];
        for _ in 0..inp.backspace {
            line.pop();
        }
        for ch in inp.text.chars().filter(|c| !c.is_control()) {
            if width(line) + glyph(ch).adv <= max && line.chars().count() < rules::MAX_CHARS {
                line.push(ch);
            }
        }
        false
    }

    /// Le bouton « Terminé » : x, y, largeur, hauteur.
    pub fn done_rect(w: f32, h: f32, s: f32) -> [f32; 4] {
        let (bw, bh) = (90.0 * s, 16.0 * s);
        [((w - bw) / 2.0).floor(), (h * 0.5 + 60.0 * s).floor(), bw, bh]
    }

    /// Le curseur est-il sur le bouton « Terminé » ?
    pub fn done_hit(mouse: (f32, f32), w: f32, h: f32, s: f32) -> bool {
        let [x, y, bw, bh] = Self::done_rect(w, h, s);
        mouse.0 >= x && mouse.0 < x + bw && mouse.1 >= y && mouse.1 < y + bh
    }

    /// L'ecran : la planche en grand, ses quatre lignes, le curseur qui clignote sur la ligne courante.
    pub fn draw(&self, ui: &mut Ui, s: f32, clock: f32, mouse: (f32, f32)) {
        let (w, h) = (ui.w, ui.h);
        let ema = woods::is_ema(self.block);
        // Sans clavier, celui de l'ecran monte, comme pour le tchat.
        crate::osk::want(&self.lines[self.line]);
        crate::osk::open(false);
        ui.rect(0.0, 0.0, w, h, [0.0, 0.0, 0.03, 0.55]);
        let title = match (ema, self.back) {
            (false, false) => "Écrire le kanban",
            (false, true) => "Écrire le dos du kanban",
            (true, false) => "Écrire l'ema",
            (true, true) => "Écrire le dos de l'ema",
        };
        ui.text(((w - Ui::text_width(title, s)) / 2.0).floor(), (h * 0.5 - 90.0 * s).floor(), s, title, [1.0, 1.0, 1.0, 1.0]);
        // La planche, dans le bois de l'essence : deux points d'ecran par point de police.
        let k = (2.0 * s).round().max(1.0);
        let (line, max) = if ema { (rules::EMA_LINE, rules::EMA_WIDTH) } else { (rules::LINE, rules::WIDTH) };
        let (bw, bh) = ((max + 8.0) * k, (4.0 * line + 8.0) * k);
        let (bx, by) = (((w - bw) / 2.0).floor(), (h * 0.5 - 56.0 * s).floor());
        let essence = woods::of(self.block).map_or(0, |f| f.1);
        let wood = crate::pixels::planks_rgb(essence);
        let rgb = |c: u32, a: f32| [(c >> 16 & 255) as f32 / 255.0, (c >> 8 & 255) as f32 / 255.0, (c & 255) as f32 / 255.0, a];
        if ema {
            for dx in [bw * 0.2, bw * 0.8 - 2.0 * k] {
                ui.rect((bx + dx).floor(), by - 8.0 * k, 2.0 * k, 8.0 * k, [0.23, 0.24, 0.29, 1.0]);
            }
        } else {
            ui.rect(((w - 8.0 * k) / 2.0).floor(), by + bh, 8.0 * k, 7.0 * k, rgb(wood[3], 1.0));
        }
        ui.rect(bx - k, by - k, bw + 2.0 * k, bh + 2.0 * k, rgb(wood[3], 1.0));
        ui.rect(bx, by, bw, bh, rgb(wood[1], 1.0));
        ui.rect(bx, by + bh - 2.0 * k, bw, 2.0 * k, rgb(wood[2], 1.0));
        let ink = if self.glow { rules::ink_rgb(self.color) } else { rules::dark_rgb(self.color, false) };
        for (i, text) in self.lines.iter().enumerate() {
            let ty = by + (4.0 + i as f32 * line) * k;
            let tw = width(text) * k;
            let tx = ((w - tw) / 2.0).floor();
            if i == self.line {
                ui.rect(bx + 2.0 * k, ty - k, bw - 4.0 * k, 10.0 * k, [1.0, 1.0, 1.0, 0.16]);
            }
            ui.ink(tx, ty, k, text, rgb(ink, 1.0));
            if i == self.line && (clock * 2.0) as i32 % 2 == 0 {
                ui.rect(tx + tw, ty + 7.0 * k, 5.0 * k, k, rgb(ink, 1.0));
            }
        }
        let [x, y, dw, dh] = Self::done_rect(w, h, s);
        let over = Self::done_hit(mouse, w, h, s);
        ui.rect(x - s, y - s, dw + 2.0 * s, dh + 2.0 * s, crate::ui::INK);
        ui.rect(x, y, dw, dh, if over { [0.93, 0.36, 0.32, 1.0] } else { [0.78, 0.22, 0.2, 1.0] });
        let label = "Terminé";
        ui.text((x + (dw - Ui::text_width(label, s)) / 2.0).floor(), y + 4.0 * s, s, label, [1.0, 1.0, 1.0, 1.0]);
        let hint = "Entrée : ligne suivante   Échap : terminer";
        ui.text(((w - Ui::text_width(hint, s)) / 2.0).floor(), y + dh + 6.0 * s, s, hint, [0.8, 0.82, 0.9, 1.0]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_fit_their_board() {
        // La table des lettres se remplit avec l'atlas.
        let _ = atlas::build();
        // Une lettre large fait six points avec son espace : quinze tiennent sur le kanban, dix sur l'ema.
        assert_eq!(width("M"), 6.0);
        assert_eq!((max_width(woods::sign(woods::SUGI)), max_width(woods::wall_ema(woods::SUGI))), (90.0, 60.0));
        let mut e = Editor::open([0, 0, 0], false, woods::sign(woods::SUGI), &Sign::default());
        let key = |pressed: Vec<KeyCode>, text: &str, backspace: u32| Input { pressed, text: text.to_string(), backspace, ..Default::default() };
        assert!(!e.keys(&key(vec![], &"M".repeat(40), 0)));
        assert_eq!(e.lines[0].len(), 15);
        // Entree passe a la ligne suivante, la fleche du haut revient, le retour arriere efface.
        e.keys(&key(vec![KeyCode::Enter], "été", 0));
        assert_eq!((e.line, e.lines[1].as_str()), (1, "été"));
        e.keys(&key(vec![KeyCode::ArrowUp], "", 2));
        assert_eq!((e.line, e.lines[0].len()), (0, 13));
        e.keys(&key(vec![KeyCode::ArrowUp], "", 0));
        assert_eq!(e.line, 3);
        e.keys(&key(vec![KeyCode::ArrowDown], "", 0));
        assert_eq!(e.line, 0);
        assert!(e.keys(&key(vec![KeyCode::Escape], "", 0)));
        // L'ema est plus etroit ; il s'ouvre sur ce que sa face porte deja, dans son encre.
        let mut written = Sign::default();
        written.sides[1] = rules::Side { lines: ["dos".into(), String::new(), String::new(), String::new()], color: shared::dyes::RED, glow: true };
        let mut e = Editor::open([0, 0, 0], true, woods::ema(woods::SUGI), &written);
        assert_eq!((e.lines[0].as_str(), e.color, e.glow), ("dos", shared::dyes::RED, true));
        e.line = 1;
        e.keys(&key(vec![], &"M".repeat(40), 0));
        assert_eq!(e.lines[1].len(), 10);
    }

    #[test]
    fn a_written_sign_draws_the_face_one_reads() {
        let _ = atlas::build();
        let (ahead, behind) = (Vec3::new(0.0, 1.0, 5.0), Vec3::new(0.0, 1.0, -5.0));
        let stand = woods::sign(woods::SUGI);
        let draw = |b: B, m: u8, sign: Option<&Sign>, eye: Vec3| {
            let mut v = Vec::new();
            push_sign(&mut v, Vec3::ZERO, b, m, sign, eye, [255, 0, 0, 0]);
            v
        };
        let mut sign = Sign::default();
        // La planche et le pied : deux boites, et rien d'ecrit.
        let blank = draw(stand, 0, Some(&sign), ahead).len();
        assert_eq!(blank, 2 * 36);
        sign.sides[0].lines[0] = "ab".to_string();
        sign.sides[1].lines[3] = "c".to_string();
        // Le devant regarde vers +z : de ce cote on lit ses deux lettres, de l'autre celle du dos ; de loin
        // (sans ecrit donne), la planche seule.
        let (front, back) = (draw(stand, 0, Some(&sign), ahead), draw(stand, 0, Some(&sign), behind));
        assert_eq!((front.len(), back.len(), draw(stand, 0, None, ahead).len()), (blank + 12, blank + 6, blank));
        let (front, back) = (&front[blank..], &back[blank..]);
        assert!(front.iter().all(|p| p.pos[2] > 1.0 / 24.0 && p.pos[2] < 1.0 / 24.0 + 0.01));
        assert!(back.iter().all(|p| p.pos[2] < -1.0 / 24.0 && p.pos[2] > -1.0 / 24.0 - 0.01));
        // « a » est a gauche de « b » pour qui lit le devant (x croissant) ; la premiere ligne est en haut de la
        // planche, la quatrieme en bas ; le texte tient sur la planche.
        assert!(front[0].pos[0] < front[6].pos[0]);
        assert!(front[0].pos[1] > 0.84 && back[0].pos[1] < 0.82);
        assert!(front.iter().chain(back).all(|p| p.pos[0].abs() < 0.5 && p.pos[1] > 7.0 / 12.0 && p.pos[1] < 7.0 / 12.0 + 0.5));
        // L'encre qui ne luit pas : quatre dixiemes de sa couleur, sous la lumiere du monde.
        assert!(front.iter().all(|p| p.color == [0, 0, 0, 255] && p.light == [255, 0, 0, 0]));
        // Qui luit se borde de pres : huit copies sombres de plus, et rien ne prend l'ombre du monde. De loin, le
        // lisere s'en va, sauf pour l'encre noire.
        sign.sides[0].glow = true;
        sign.sides[0].color = shared::dyes::RED;
        let lit = draw(stand, 0, Some(&sign), ahead);
        assert_eq!(lit.len(), blank + 2 * 9 * 6);
        assert!(lit[blank..].iter().all(|p| p.light == [0, 0, 255, 0]));
        assert_eq!((lit[blank].color, lit[blank + 2 * 8 * 6].color), ([102, 0, 0, 255], [255, 0, 0, 255]));
        let far = Vec3::new(0.0, 1.0, 30.0);
        assert_eq!(draw(stand, 0, Some(&sign), far).len(), blank + 2 * 6);
        sign.sides[0].color = shared::dyes::BLACK;
        let ink = draw(stand, 0, Some(&sign), far);
        assert_eq!((ink.len(), ink[blank].color, ink[blank + 2 * 8 * 6].color), (blank + 2 * 9 * 6, [0xF0, 0xEB, 0xCC, 255], [0, 0, 0, 255]));
        // Le kanban plaque (il regarde +z, le sens 2) ne montre que son devant, contre son mur ; l'ema a sa
        // potence : la planche, la potence et deux chaines ; pendu, la planche et deux chaines, droites ou jointes.
        let wall = woods::wall_sign(woods::SUGI);
        assert_eq!((draw(wall, 2, Some(&sign), ahead).len(), draw(wall, 2, Some(&sign), behind).len()), (36 + 2 * 9 * 6, 36));
        assert!(draw(wall, 2, Some(&sign), ahead)[36..].iter().all(|p| p.pos[2] > -0.5 + 1.0 / 12.0 && p.pos[2] < -0.5 + 1.0 / 12.0 + 0.01));
        assert_eq!(draw(woods::wall_ema(woods::SUGI), 2, None, ahead).len(), 4 * 36);
        let (straight, joined) = (draw(woods::ema(woods::SUGI), 0, None, ahead), draw(woods::ema(woods::SUGI), woods::EMA_MIDDLE, None, ahead));
        assert_eq!((straight.len(), joined.len()), (3 * 36, 3 * 36));
        // Les chaines droites montent a la verticale de leurs attaches ; jointes, elles se rejoignent au milieu.
        let top = |v: &[Vtx]| v[36..].iter().filter(|p| p.pos[1] > 0.99).map(|p| p.pos[0].abs()).fold(0.0f32, f32::max);
        assert!(top(&straight) > 0.25 && top(&joined) < 0.1, "{} {}", top(&straight), top(&joined));
        // L'ema ecrit : ses lettres tiennent sur sa planche de dix seiziemes.
        sign.sides[0] = rules::Side { lines: ["MMMMMMMMMM".into(), "b".into(), "c".into(), "dg".into()], ..Default::default() };
        let ema = draw(woods::ema(woods::SUGI), 0, Some(&sign), ahead);
        assert!(ema[3 * 36..].iter().all(|p| p.pos[0].abs() < 7.0 / 16.0 && p.pos[1] > 0.0 && p.pos[1] < 10.0 / 16.0), "le texte de l'ema deborde");
    }
}
