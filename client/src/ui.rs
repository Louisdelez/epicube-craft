//! Dessin 2D de l'interface, en pixels (origine en haut a gauche), en pixel art :
//! police a points, cadres aux coins en escalier, tout aligne sur la grille.
use crate::atlas::{glyph, tile_uv, FONT_PX};
use crate::gfx::V2;
use shared::blocks::{self, t, Shape};
use shared::items::{self, Stack};

/// Encre des contours de l'interface.
pub const INK: [f32; 4] = [0.07, 0.06, 0.13, 1.0];
/// L'etoffe sur l'icone d'une banniere (voir `pixels::banner_tiles`) : x, y, largeur et hauteur, en points de
/// l'icone (32 de cote).
pub const BANNER_CLOTH: [f32; 4] = [9.0, 3.0, 14.0, 28.0];

pub struct Ui {
    pub v: Vec<V2>,
    pub w: f32,
    pub h: f32,
    /// De quoi pointer les aiguilles des hōi-ban et du wadokei ; sans lui, leur icone simple.
    pub dials: Option<Dials>,
    /// C18 : les sommets qui lisent la page des images de la galerie des captures plutot que l'atlas (`photo`).
    pub photos: Vec<std::ops::Range<u32>>,
    /// Les vues en trois dimensions a dessiner, et les sommets qui lisent leur image (`vues`).
    pub demandes: Vec<crate::vues::Demande>,
    pub vues: Vec<std::ops::Range<u32>>,
}

/// Ce que lisent les aiguilles (voir `shared::hoiban::needle`) : ou l'on est, ou l'on regarde, dans quel monde, le
/// point d'apparition, le lieu de la derniere mort, l'heure, et le temps qui passe (pour l'affolement).
#[derive(Clone, Copy, Debug, Default)]
pub struct Dials {
    pub pos: [f64; 3],
    pub yaw: f64,
    pub dim: shared::terre::Terre,
    /// Le point d'apparition, et son pays.
    pub spawn: ([i32; 3], shared::terre::Terre),
    pub death: Option<[i32; 4]>,
    /// Le portail entre pays le plus proche, pour la boussole des deux rives.
    pub rive: Option<[i32; 3]>,
    pub time: f64,
    pub t: f64,
}

impl Dials {
    /// L'angle de l'aiguille de cette pile (0 en haut, positif vers la droite), si elle en a une.
    pub fn needle(&self, st: &Stack) -> Option<f32> {
        if st.id == shared::apport::BOUSSOLE_RIVES {
            use shared::hoiban::{bearing_en, spin};
            return Some(self.rive.map_or_else(|| spin(self.t), |p| bearing_en(self.dim, self.pos, self.yaw, [p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5])) as f32);
        }
        shared::hoiban::needle(st.id, (st.art, st.plus), self.pos, self.yaw, self.dim, self.spawn, self.death, self.time, self.t).map(|a| a as f32)
    }
}

fn mixc(a: [f32; 4], b: [f32; 4], k: f32) -> [f32; 4] {
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k, a[3]]
}

thread_local! {
    /// G21 : le contraste eleve des menus (reglage « contraste eleve »).
    static CONTRAST: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub fn set_contrast(on: bool) {
    CONTRAST.with(|c| c.set(on));
}

pub fn contrast() -> bool {
    CONTRAST.with(|c| c.get())
}

impl Ui {
    pub fn new(w: f32, h: f32) -> Ui {
        Ui { v: Vec::new(), w, h, dials: None, photos: Vec::new(), demandes: Vec::new(), vues: Vec::new() }
    }

    fn ndc(&self, p: [f32; 2]) -> [f32; 2] {
        [p[0] / self.w * 2.0 - 1.0, 1.0 - p[1] / self.h * 2.0]
    }

    /// Quadrilatere quelconque : quatre points, leurs UV et leurs couleurs.
    pub fn quad4(&mut self, p: [[f32; 2]; 4], uv: [[f32; 2]; 4], c: [[f32; 4]; 4]) {
        for k in [0, 1, 2, 0, 2, 3] {
            self.v.push(V2 { pos: self.ndc(p[k]), uv: uv[k], color: c[k] });
        }
    }

    fn quad(&mut self, x: f32, y: f32, w: f32, h: f32, uv: [f32; 4], color: [f32; 4]) {
        self.quad4(
            [[x, y], [x + w, y], [x + w, y + h], [x, y + h]],
            [[uv[0], uv[1]], [uv[2], uv[1]], [uv[2], uv[3]], [uv[0], uv[3]]],
            [color; 4],
        );
    }

    /// G21 : tourne de `angle` et agrandit de `k`, autour de (`cx`, `cy`), tout ce qui a ete dessine depuis `mark`.
    pub fn transform_since(&mut self, mark: usize, cx: f32, cy: f32, angle: f32, k: f32) {
        let (sin, cos) = angle.sin_cos();
        let (w, h) = (self.w, self.h);
        for v in &mut self.v[mark..] {
            let (x, y) = ((v.pos[0] + 1.0) / 2.0 * w - cx, (1.0 - v.pos[1]) / 2.0 * h - cy);
            let (rx, ry) = ((x * cos - y * sin) * k + cx, (x * sin + y * cos) * k + cy);
            v.pos = [rx / w * 2.0 - 1.0, 1.0 - ry / h * 2.0];
        }
    }

    /// G21 : une case de l'atlas etiree sur un rectangle (le voile du torii, plein ecran).
    pub fn sprite(&mut self, x: f32, y: f32, w: f32, h: f32, tile: shared::items::Id, color: [f32; 4]) {
        let (u, v) = tile_uv(tile);
        let e = 1.0 / 32.0;
        self.quad(x, y, w, h, [u, v, u + e, v + e], color);
    }

    /// G37 : une region de l'atlas (u, v du coin haut-gauche puis du coin bas-droit), etiree sur ce rectangle.
    pub fn image(&mut self, x: f32, y: f32, w: f32, h: f32, uv: [f32; 4], color: [f32; 4]) {
        self.quad(x, y, w, h, uv, color);
    }

    /// C18 : une region de la page des images de la galerie (`shashin::uv`), etiree sur ce rectangle.
    pub fn photo(&mut self, x: f32, y: f32, w: f32, h: f32, uv: [f32; 4]) {
        let start = self.v.len() as u32;
        self.quad(x, y, w, h, uv, [1.0; 4]);
        let end = self.v.len() as u32;
        match self.photos.last_mut() {
            Some(r) if r.end == start => r.end = end,
            _ => self.photos.push(start..end),
        }
    }

    /// Un quadrilatere de l'image des photos.
    pub fn photo4(&mut self, p: [[f32; 2]; 4], uv: [[f32; 2]; 4], c: [[f32; 4]; 4]) {
        let start = self.v.len() as u32;
        self.quad4(p, uv, c);
        let end = self.v.len() as u32;
        match self.photos.last_mut() {
            Some(r) if r.end == start => r.end = end,
            _ => self.photos.push(start..end),
        }
    }

    /// Une vue en trois dimensions, sur ce rectangle. L'image des vues a la taille de l'ecran : chacune s'y dessine la ou elle se montre.
    pub fn vue(&mut self, x: f32, y: f32, w: f32, h: f32, mut d: crate::vues::Demande) {
        // (Le carre visible seulement : la camera a deja compte ce qui deborde.)
        let (x, y) = (x.floor().max(0.0), y.floor().max(0.0));
        let (w, h) = (w.floor().min(self.w - x), h.floor().min(self.h - y));
        if w < 2.0 || h < 2.0 {
            return;
        }
        d.rect = [x as u32, y as u32, w as u32, h as u32];
        let start = self.v.len() as u32;
        self.quad(x, y, w, h, [x / self.w, y / self.h, (x + w) / self.w, (y + h) / self.h], [1.0; 4]);
        self.vues.push(start..self.v.len() as u32);
        self.demandes.push(d);
    }

    /// Ajoute un autre dessin par-dessus celui-ci, avec ses images et ses vues.
    pub fn poser(&mut self, u: Ui) {
        let n = self.v.len() as u32;
        self.v.extend(u.v);
        self.photos.extend(u.photos.into_iter().map(|r| r.start + n..r.end + n));
        self.vues.extend(u.vues.into_iter().map(|r| r.start + n..r.end + n));
        self.demandes.extend(u.demandes);
    }

    /// Coupe a ce rectangle tout ce qui a ete dessine depuis `mark` : une fenetre ne deborde pas de son cadre.
    pub fn rogner(&mut self, mark: usize, [x, y, w, h]: [f32; 4]) {
        let (a, b) = (self.ndc([x, y]), self.ndc([x + w, y + h]));
        let (bas, haut) = ([a[0], b[1]], [b[0], a[1]]);
        let dedans = |v: &V2| v.pos[0] >= bas[0] && v.pos[0] <= haut[0] && v.pos[1] >= bas[1] && v.pos[1] <= haut[1];
        if self.v[mark..].iter().all(dedans) {
            return;
        }
        let vieux = self.v.split_off(mark);
        // Ce que deviennent les plages qui lisent une autre image.
        let mut debuts: Vec<u32> = Vec::with_capacity(vieux.len() / 3 + 1);
        let mut poly: Vec<V2> = Vec::with_capacity(8);
        for t in vieux.chunks_exact(3) {
            debuts.push(self.v.len() as u32);
            if t.iter().all(dedans) {
                self.v.extend_from_slice(t);
                continue;
            }
            poly.clear();
            poly.extend_from_slice(t);
            for (k, borne, sens) in [(0, bas[0], 1.0), (0, haut[0], -1.0), (1, bas[1], 1.0), (1, haut[1], -1.0f32)] {
                let l = std::mem::take(&mut poly);
                let d = |v: &V2| (v.pos[k] - borne) * sens;
                for i in 0..l.len() {
                    let (p, q) = (&l[i], &l[(i + 1) % l.len()]);
                    let (dp, dq) = (d(p), d(q));
                    if dp >= 0.0 {
                        poly.push(*p);
                    }
                    if (dp > 0.0 && dq < 0.0) || (dp < 0.0 && dq > 0.0) {
                        let f = dp / (dp - dq);
                        let m = |a: f32, b: f32| a + (b - a) * f;
                        let mut n = V2 { pos: [m(p.pos[0], q.pos[0]), m(p.pos[1], q.pos[1])], uv: [m(p.uv[0], q.uv[0]), m(p.uv[1], q.uv[1])], color: std::array::from_fn(|c| m(p.color[c], q.color[c])) };
                        n.pos[k] = borne;
                        poly.push(n);
                    }
                }
            }
            for i in 2..poly.len() {
                self.v.extend([poly[0], poly[i - 1], poly[i]]);
            }
        }
        debuts.push(self.v.len() as u32);
        let mark = mark as u32;
        let neuf = |i: u32| if i < mark { i } else { debuts[((i - mark) / 3) as usize] };
        for r in self.photos.iter_mut().chain(&mut self.vues) {
            *r = neuf(r.start)..neuf(r.end);
        }
    }

    pub fn white() -> [f32; 2] {
        let (u, v) = tile_uv(t::WHITE);
        [u + 0.5 / 32.0, v + 0.5 / 32.0]
    }

    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: [f32; 4]) {
        let [u, v] = Self::white();
        self.quad(x, y, w, h, [u, v, u, v], color);
    }

    /// Rectangle dont chaque coin a sa couleur (haut-gauche, haut-droit, bas-droit, bas-gauche).
    pub fn gradient(&mut self, x: f32, y: f32, w: f32, h: f32, c: [[f32; 4]; 4]) {
        let uv = Self::white();
        self.quad4([[x, y], [x + w, y], [x + w, y + h], [x, y + h]], [uv; 4], c);
    }

    /// Disque en pixel art : des bandes horizontales de `step` pixels de haut.
    pub fn disc(&mut self, cx: f32, cy: f32, radius: f32, step: f32, color: [f32; 4]) {
        let n = (radius / step).floor() as i32;
        for j in -n..n {
            let y = (j as f32 + 0.5) * step;
            let half = ((radius * radius - y * y).max(0.0).sqrt() / step).round() * step;
            self.rect(cx - half, cy + j as f32 * step, half * 2.0, step, color);
        }
    }

    /// Un panneau plat aux coins ronds, au contour a peine plus clair (`light`). `t` : la taille d'un point d'interface.
    #[allow(clippy::too_many_arguments)]
    pub fn bevel(&mut self, x: f32, y: f32, w: f32, h: f32, t: f32, fill: [f32; 4], light: [f32; 4], _dark: [f32; 4]) {
        let r = (3.0 * t).min(h / 3.0);
        self.rond(x, y, w, h, r, fill);
        let c = mixc(fill, light, 0.35);
        self.contour(x, y, w, h, r, (t * 0.5).round(), [c[0], c[1], c[2], fill[3] * 0.9]);
    }

    /// Tuile de l'atlas ; `frac` < 1 n'en dessine que la partie gauche.
    pub fn tile(&mut self, x: f32, y: f32, size: f32, tile: shared::items::Id, frac: f32, color: [f32; 4]) {
        let (u, v) = tile_uv(tile);
        let e = 1.0 / 32.0;
        self.quad(x.floor(), y.floor(), (size * frac).floor(), size.floor(), [u, v, u + e * frac, v + e], color);
    }

    /// Icone du HUD (coeur, onigiri, cuirasse, bulle) : 9 x 9 points, un point par unite d'interface.
    /// `from`, `count` : colonnes a dessiner, pour n'en montrer que la moitie.
    #[allow(clippy::too_many_arguments)]
    pub fn hud(&mut self, x: f32, y: f32, s: f32, tile: shared::items::Id, from: usize, count: usize, color: [f32; 4]) {
        let (u, v) = tile_uv(tile);
        let dot = crate::pixels::HUD_PX as f32 / crate::atlas::AT as f32;
        let (from, count) = (from as f32, count as f32);
        self.quad(
            x.floor() + from * s,
            y.floor(),
            count * s,
            crate::pixels::HUD_DOTS as f32 * s,
            [u + from * dot, v, u + (from + count) * dot, v + crate::pixels::HUD_DOTS as f32 * dot],
            color,
        );
    }

    /// Bloc vu en perspective : dessus, face gauche et face droite.
    fn cube(&mut self, x: f32, y: f32, size: f32, b: blocks::B) {
        let e = 1.0 / 32.0;
        let pt = |px: f32, py: f32| [x + px * size, y + py * size];
        let face = |ui: &mut Ui, p: [[f32; 2]; 4], side: usize, shade: f32| {
            let (u, v) = tile_uv(blocks::tile(b, 0, side));
            ui.quad4(p, [[u, v], [u + e, v], [u + e, v + e], [u, v + e]], [[shade, shade, shade, 1.0]; 4]);
        };
        // Silhouette a l'encre, puis les trois faces.
        let uvw = Self::white();
        let o = 0.04;
        let hexa = [pt(0.5, 0.04 - o), pt(0.96 + o, 0.27), pt(0.96 + o, 0.75), pt(0.5, 0.98 + o), pt(0.04 - o, 0.75), pt(0.04 - o, 0.27)];
        for k in 1..5 {
            for q in [hexa[0], hexa[k], hexa[k + 1]] {
                self.v.push(V2 { pos: self.ndc(q), uv: uvw, color: INK });
            }
        }
        face(self, [pt(0.04, 0.27), pt(0.5, 0.04), pt(0.96, 0.27), pt(0.5, 0.5)], 2, 1.0);
        face(self, [pt(0.04, 0.27), pt(0.5, 0.5), pt(0.5, 0.98), pt(0.04, 0.75)], 4, 0.8);
        face(self, [pt(0.5, 0.5), pt(0.96, 0.27), pt(0.96, 0.75), pt(0.5, 0.98)], 0, 0.62);
    }

    /// Demi-bloc, marche, palissade ou natte vus comme le cube : leurs boites, des plus basses et plus
    /// lointaines aux plus proches.
    fn shaped(&mut self, x: f32, y: f32, size: f32, b: blocks::B) {
        let e = 1.0 / 32.0;
        // Meme vue que `cube` : le coin (0, 1, 0) en haut, +X a droite, +Z a gauche.
        let pt = |p: [f32; 3]| [x + (0.5 + 0.46 * (p[0] - p[2])) * size, y + (0.04 + 0.23 * (p[0] + p[2]) + 0.48 * (1.0 - p[1])) * size];
        // Une palissade montre un troncon, poteau et traverses.
        let near = |dx: i32, dz: i32| if dz == 0 && dx != 0 { b } else { blocks::AIR };
        let meuble = shared::apport::meuble_de(b);
        let mut pieces: Vec<blocks::Piece> = if meuble { shared::usa::meubles::en_main(b) } else { blocks::boxes(b, 0, false, near).into_iter().map(|x| (x, std::array::from_fn(|f| blocks::tile(b, 0, f)), false)).collect() };
        if meuble {
            // Du plus loin au plus pres de l'oeil, qui regarde le coin (1, 1, 1).
            pieces.sort_by(|a, c| (a.0[0] + a.0[3] + a.0[2] + a.0[5] + a.0[1] + a.0[4]).total_cmp(&(c.0[0] + c.0[3] + c.0[2] + c.0[5] + c.0[1] + c.0[4])));
        } else {
            pieces.sort_by(|a, c| (a.0[1], a.0[0] + a.0[2]).partial_cmp(&(c.0[1], c.0[0] + c.0[2])).unwrap_or(std::cmp::Ordering::Equal));
        }
        let parts: Vec<blocks::Box6> = pieces.iter().map(|p| p.0).collect();
        let uvw = Self::white();
        for k in &parts {
            let ring = [[k[0], k[4], k[2]], [k[3], k[4], k[2]], [k[3], k[1], k[2]], [k[3], k[1], k[5]], [k[0], k[1], k[5]], [k[0], k[4], k[5]]].map(pt);
            let c = ring.iter().fold([0.0, 0.0], |a, q| [a[0] + q[0] / 6.0, a[1] + q[1] / 6.0]);
            let grow = 0.04 * size;
            let ring = ring.map(|q| {
                let (dx, dy) = (q[0] - c[0], q[1] - c[1]);
                let l = (dx * dx + dy * dy).sqrt().max(1e-3);
                [q[0] + dx / l * grow, q[1] + dy / l * grow]
            });
            for i in 1..5 {
                for q in [ring[0], ring[i], ring[i + 1]] {
                    self.v.push(V2 { pos: self.ndc(q), uv: uvw, color: crate::ui::INK });
                }
            }
        }
        for (k, tiles, _) in &pieces {
            let (x0, y0, z0, x1, y1, z1) = (k[0], k[1], k[2], k[3], k[4], k[5]);
            let face = |ui: &mut Ui, corners: [[f32; 3]; 4], tex: [[f32; 2]; 4], side: usize, shade: f32| {
                let (u, v) = tile_uv(tiles[side]);
                let uv = tex.map(|q| [u + q[0].clamp(0.0, 1.0) * e, v + q[1].clamp(0.0, 1.0) * e]);
                ui.quad4(corners.map(pt), uv, [[shade, shade, shade, 1.0]; 4]);
            };
            face(self, [[x0, y1, z1], [x0, y1, z0], [x1, y1, z0], [x1, y1, z1]], [[1.0 - z1, x0], [1.0 - z0, x0], [1.0 - z0, x1], [1.0 - z1, x1]], 2, 1.0);
            face(self, [[x0, y1, z1], [x1, y1, z1], [x1, y0, z1], [x0, y0, z1]], [[x0, 1.0 - y1], [x1, 1.0 - y1], [x1, 1.0 - y0], [x0, 1.0 - y0]], 4, 0.8);
            face(self, [[x1, y1, z1], [x1, y1, z0], [x1, y0, z0], [x1, y0, z1]], [[1.0 - z1, 1.0 - y1], [1.0 - z0, 1.0 - y1], [1.0 - z0, 1.0 - y0], [1.0 - z1, 1.0 - y0]], 0, 0.62);
        }
    }

    /// Icone d'un objet, sans quantite.
    pub fn icon(&mut self, x: f32, y: f32, size: f32, id: shared::items::Id, tint: [f32; 4]) {
        // Un ema d'invocation : sa plaque et ses motifs, aux deux couleurs de sa creature.
        if let Some(kind) = shared::ema::kind_of(id) {
            let [a, b] = crate::ema::colors(kind);
            let mul = |c: [f32; 3]| [c[0] * tint[0], c[1] * tint[1], c[2] * tint[2], tint[3]];
            self.tile(x, y, size, blocks::t::EMA_ICON, 1.0, mul(a));
            self.tile(x, y, size, blocks::t::EMA_SPOTS, 1.0, mul(b));
            return;
        }
        let sh = if blocks::is_block_item(id) { blocks::shape(id) } else { Shape::None };
        if shared::apport::meuble_de(id) && tint[0] > 0.9 {
            self.shaped(x, y, size, id);
        } else if sh == Shape::Cube && tint[0] > 0.9 {
            self.cube(x, y, size, id);
        } else if matches!(sh, Shape::Slab | Shape::Stairs | Shape::Fence | Shape::Gate | Shape::Shelf) && tint[0] > 0.9 {
            // En relief ; une natte, vue de biais, ne serait qu'un trait : elle se montre a plat, comme l'echelle.
            self.shaped(x, y, size, id);
        } else {
            self.tile(x, y, size, items::icon(id), 1.0, tint);
        }
    }

    /// L'etoffe d'une banniere (sa couleur de fond, ses motifs), large de `w` et deux fois plus haute. Elle se
    /// montre des qu'elle est peinte dans l'atlas : a l'image suivante.
    pub fn cloth(&mut self, x: f32, y: f32, w: f32, color: u8, art: u64) {
        if let Some(uv) = crate::nobori::design(color, art) {
            self.quad(x.floor(), y.floor(), w.floor(), (2.0 * w).floor(), uv, [1.0; 4]);
        }
    }

    /// Le cadran d'un hōi-ban, d'une boussole des ames ou d'un wadokei, son aiguille a l'angle `a` (0 en haut,
    /// positif vers la droite) : un boitier rond, sa face, ses quatre reperes, l'aiguille en losange.
    pub fn dial(&mut self, x: f32, y: f32, size: f32, id: shared::items::Id, a: f32) {
        let px = size / 16.0;
        let (cx, cy) = (x + size / 2.0, y + size / 2.0);
        let rgb = |c: u32| [((c >> 16) & 255) as f32 / 255.0, ((c >> 8) & 255) as f32 / 255.0, (c & 255) as f32 / 255.0, 1.0];
        let (case, face, mark, tip, tail) = match id {
            items::TAMASHII_HOIBAN => (0x2A4A58, 0x14202A, 0x4A8A98, 0x70F0E0, 0x2A6A70),
            shared::apport::BOUSSOLE_RIVES => (0x3FA7A0, 0xF2E8D0, 0x1F6E6A, 0xB02438, 0x2A4E9A),
            items::WADOKEI => (0x2A1A14, 0xF2E6C8, 0xB0303A, 0xE0B040, 0xE0B040),
            _ => (0xB8903A, 0xF2E8D0, 0x7A5A20, 0xD03030, 0xE8E8EC),
        };
        self.disc(cx, cy, 7.5 * px, px, INK);
        self.disc(cx, cy, 7.0 * px, px, rgb(case));
        self.disc(cx, cy, 5.5 * px, px, rgb(face));
        // Le wadokei : la moitie basse du cadran (la nuit) plus sombre.
        if id == items::WADOKEI {
            for j in 0..5 {
                let yy = (j as f32 + 0.5) * px;
                let half = ((5.5 * px).powi(2) - yy * yy).max(0.0).sqrt();
                let half = (half / px).round() * px;
                self.rect(cx - half, cy + j as f32 * px, half * 2.0, px, rgb(0x3A3050));
            }
        }
        for (dx, dy) in [(0.0, -4.5), (4.5, 0.0), (0.0, 4.5), (-4.5, 0.0)] {
            self.rect((cx + (dx - 0.5) * px).floor(), (cy + (dy - 0.5) * px).floor(), px.ceil(), px.ceil(), rgb(mark));
        }
        let d = [a.sin(), -a.cos()];
        let p = [a.cos(), a.sin()];
        let at = |k: f32, w: f32| [cx + d[0] * k * px + p[0] * w * px, cy + d[1] * k * px + p[1] * w * px];
        let [u, v] = Self::white();
        let uv = [[u, v]; 4];
        let (front, back) = if id == items::WADOKEI { (5.0, 1.0) } else { (4.8, 3.6) };
        self.quad4([at(front, 0.0), at(0.0, 1.0), at(0.0, 0.0), at(0.0, -1.0)], uv, [rgb(tip); 4]);
        self.quad4([at(-back, 0.0), at(0.0, -1.0), at(0.0, 0.0), at(0.0, 1.0)], uv, [rgb(tail); 4]);
        self.rect((cx - 0.5 * px).floor(), (cy - 0.5 * px).floor(), px.ceil(), px.ceil(), INK);
    }

    /// Icone d'une pile, avec sa quantite et sa barre d'usure.
    pub fn item(&mut self, x: f32, y: f32, size: f32, st: &Stack) {
        let (id, art) = crate::pieces::reel(st.id, st.art);
        let st = &Stack { id, art, ..*st };
        match self.dials.and_then(|d| d.needle(st)) {
            Some(a) => self.dial(x, y, size, st.id, a),
            None if st.id == shared::apport::PIECE as shared::items::Id || st.id == shared::apport::OUVRAGE || crate::pieces::dessine(st.id, st.art) => self.tile(x, y, size, crate::pieces::tuile(st.art), 1.0, [1.0; 4]),
            None if st.id == shared::apport::LOT => {
                let c = shared::lots::compo(st.art);
                let tint = c.as_ref().map_or([1.0; 4], |c| {
                    let [r, g, b] = shared::lots::couleur(c).map(|v| v as f32 / 255.0);
                    [r, g, b, 1.0]
                });
                let loupe = c.is_some_and(|c| shared::lots::de_metal(&c));
                self.tile(x, y, size, if loupe { shared::apport::T_SCIENCE + shared::apport::S_LOUPE } else { shared::items::icon(st.id) }, 1.0, tint)
            }
            // Une chute : un eclat de la couleur de sa matiere.
            None if st.id == shared::apport::CHUTE => {
                let c = shared::sortes::chute(st).and_then(|(id, _)| shared::sortes::du_stack(&Stack::new(id, 1)));
                let [r, g, b] = c.map_or([200, 200, 200], |c| crate::pieces::teinte(&c)).map(|v| (v as f32 / 255.0 * 1.1).min(1.0));
                // Une charge prise a un tas : son petit tas.
                let tas = shared::portage::divise(st).is_some_and(|(de, _)| shared::blocks::is_block_item(de.id));
                self.tile(x, y, size, shared::items::icon(if tas { shared::apport::LOT } else { st.id }), 1.0, [r, g, b, 1.0])
            }
            // Le cuir teint : l'icone a sa couleur (`somekawa`), eclaircie pour que le cuir brun ne l'assombrisse pas.
            None => {
                let tint = shared::somekawa::color(st).map_or([1.0; 4], |c| {
                    let ch = |k: u32| ((c >> k & 255) as f32 / 255.0 * 1.6).min(1.0);
                    [ch(16), ch(8), ch(0), 1.0]
                });
                self.icon(x, y, size, st.id, tint)
            }
        }
        // G49 : la tete de joueur a profil montre le visage de son joueur, et son chapeau.
        if st.id == shared::dokuro::HITO as shared::items::Id && st.art != 0 {
            let slot = crate::skin::profile_slot(st.art);
            for (over, k) in [(false, 0.62), (true, 0.68)] {
                let r = crate::skin::head_rects(slot, over)[4];
                let d = size * (1.0 - k) / 2.0;
                self.image(x + d, y + d, size * k, size * k, r, [1.0; 4]);
            }
        }
        let s = size / 16.0;
        // Une banniere a motifs : son etoffe, sur celle de l'icone.
        if st.art != 0 {
            if let Some(uv) = shared::nobori::banner(st.id).and_then(|color| crate::nobori::design(color, st.art)) {
                let [cx, cy, cw, ch] = BANNER_CLOTH.map(|k| k / 32.0 * size);
                self.quad((x + cx).floor(), (y + cy).floor(), cw.floor(), ch.floor(), uv, [1.0; 4]);
            }
            // Un bouclier pare d'une banniere : l'etoffe sur sa planche, vue de biais comme l'icone, un peu
            // assombrie comme les faces qui ne sont pas tournees vers la lumiere.
            if st.id == items::SHIELD {
                let cloth = shared::nobori::shield_base(st.art).and_then(|color| crate::nobori::design(color, shared::nobori::layers(st.art)));
                if let (Some([u0, v0, u1, v1]), Some(quad)) = (cloth, crate::nobori::shield_icon()) {
                    let k = size / 32.0;
                    self.quad4(quad.map(|p| [x + p[0] * k, y + p[1] * k]), [[u0, v0], [u1, v0], [u1, v1], [u0, v1]], [[0.9, 0.9, 0.9, 1.0]; 4]);
                }
            }
        }
        // Une fiole montre la couleur de son remede, au col et sur la panse ; une ya enduite, a sa pointe.
        if let Some(p) = shared::potion::of(st) {
            let c = shared::potion::color(p);
            let col = [((c >> 16) & 255) as f32 / 255.0, ((c >> 8) & 255) as f32 / 255.0, (c & 255) as f32 / 255.0, 0.75];
            if st.id == items::TIPPED_ARROW {
                self.rect(x + 9.0 * s, y + 2.0 * s, 4.0 * s, 4.0 * s, col);
            } else {
                self.rect(x + 6.0 * s, y + 9.0 * s, 4.0 * s, 4.0 * s, col);
                self.rect(x + 7.0 * s, y + 4.0 * s, 2.0 * s, 3.0 * s, col);
            }
        }
        if st.n > 1 {
            let txt = st.n.to_string();
            self.text(x + size - Ui::text_width(&txt, s) + s, y + size - 8.0 * s, s, &txt, [1.0; 4]);
        }
        let max = items::max_dur(st.id);
        if max > 0 && st.dur < max {
            let k = st.dur as f32 / max as f32;
            self.rect(x + s, y + size - 3.0 * s, size - 2.0 * s, 2.0 * s, INK);
            self.rect(x + s, y + size - 3.0 * s, ((size - 2.0 * s) * k / s).ceil() * s, s, [1.0 - k, 0.3 + 0.6 * k, 0.2, 1.0]);
        }
        // G7 : une bourse qui tient quelque chose montre son remplissage (bleu ; rouge, pleine).
        if let Some((width, full)) = shared::kinchaku::bar(crate::kinchaku::plein(st)) {
            let col = if full { [1.0, 0.33, 0.33, 1.0] } else { [0.44, 0.44, 1.0, 1.0] };
            self.rect(x + s, y + size - 3.0 * s, size - 2.0 * s, 2.0 * s, INK);
            self.rect(x + s, y + size - 3.0 * s, ((size - 2.0 * s) * width as f32 / 13.0 / s).ceil() * s, s, col);
        }
    }

    /// Nombre de pixels d'ecran par point de la police, pour l'echelle `scale` : un point de police vaut
    /// une unite d'interface, donc toujours un nombre entier de pixels. Les lettres restent nettes.
    fn font_k(scale: f32) -> f32 {
        scale.round().max(1.0)
    }

    /// Le corps des lettres pour cette echelle, en pixels.
    pub fn corps(scale: f32) -> u16 {
        (9.4 * scale).round().max(8.0) as u16
    }

    pub fn text_width(s: &str, scale: f32) -> f32 {
        Self::large(s, scale, 0)
    }

    /// La largeur d'un texte dans cette graisse (0 : le texte, 1 : gras, 2 : les grands titres).
    pub fn large(s: &str, scale: f32, graisse: u8) -> f32 {
        // G21 : la largeur du texte tel qu'il s'ecrit dans la langue choisie.
        let s = &*crate::langue::tr(s);
        let points = |c| glyph(c).adv * Self::font_k(scale);
        // G12 : les codes de couleur (`§`) ne prennent pas de place.
        if s.contains('§') {
            return crate::lettres::largeur(&shared::texte::strip(s), Self::corps(scale), graisse, points);
        }
        crate::lettres::largeur(s, Self::corps(scale), graisse, points)
    }

    /// Une ligne de lettres lisses ; `y` est le haut de sa rangee, haute de huit unites.
    fn ligne(&mut self, x: f32, y: f32, scale: f32, graisse: u8, s: &str, color: [f32; 4]) {
        use crate::lettres::{composer, Signe, CAPITALE};
        // G12 : un texte riche se dessine morceau par morceau, chacun de sa teinte (l'ombre reste sombre).
        if s.contains('§') {
            let mut pen = x;
            let shadow = color[0] < 0.05 && color[1] < 0.05 && color[2] < 0.05;
            for (tint, part) in shared::texte::segments(s) {
                let c = tint.filter(|_| !shadow).map_or(color, |t| [t[0], t[1], t[2], color[3]]);
                self.ligne(pen, y, scale, graisse, &part, c);
                pen += crate::lettres::largeur(&part, Self::corps(scale), graisse, |c| glyph(c).adv * Self::font_k(scale));
            }
            return;
        }
        let (corps, k) = (Self::corps(scale), Self::font_k(scale));
        let base = (y + 4.0 * scale + corps as f32 * CAPITALE / 2.0).round();
        let haut = (y + (8.0 * scale - FONT_PX * k) / 2.0).floor();
        let mut a_poser = Vec::with_capacity(s.len());
        composer(s, corps, graisse, x, |c| glyph(c).adv * k, |px, ch, d| {
            a_poser.push(match d {
                Signe::Lisse(c) => ([px + c.ox, base + c.oy, c.w, c.h], c.uv),
                Signe::Points => {
                    let g = glyph(ch);
                    ([px + g.ox * k, haut + g.oy * k, g.w * k, g.h * k], g.uv)
                }
            })
        });
        for ([x, y, w, h], uv) in a_poser {
            if w > 0.5 {
                self.quad(x, y, w, h, uv, color);
            }
        }
    }

    /// Des lettres en police a points, sans ombre, `k` pixels par point : l'encre d'un panneau.
    fn glyphs(&mut self, x: f32, y: f32, k: f32, s: &str, color: [f32; 4]) {
        let mut pen = x;
        for ch in shared::texte::strip(s).chars() {
            let g = glyph(ch);
            if g.w > 0.5 && ch != ' ' {
                self.quad(pen + g.ox * k, y + g.oy * k, g.w * k, g.h * k, g.uv, color);
            }
            pen += g.adv * k;
        }
    }

    /// Des lettres nues, sans ombre, a `k` pixels par point de police : l'encre d'un panneau.
    pub fn ink(&mut self, x: f32, y: f32, k: f32, s: &str, color: [f32; 4]) {
        self.glyphs(x.floor(), y.floor(), k, s, color);
    }

    /// Un texte. Clair, il porte une ombre legere : il reste lisible devant le monde.
    pub fn text(&mut self, x: f32, y: f32, scale: f32, s: &str, color: [f32; 4]) {
        self.ecrire(x, y, scale, 0, s, color);
    }
    /// Le meme en gras : un bouton, le titre d'une rubrique.
    pub fn gras(&mut self, x: f32, y: f32, scale: f32, s: &str, color: [f32; 4]) {
        self.ecrire(x, y, scale, 1, s, color);
    }
    /// Le meme sans ombre, sur un fond uni.
    pub fn plat(&mut self, x: f32, y: f32, scale: f32, graisse: u8, s: &str, color: [f32; 4]) {
        let s = &*crate::langue::tr(s);
        self.ligne(x.round(), y, scale, graisse, s, color);
    }
    /// La largeur d'un texte tel quel, sans le traduire.
    pub fn brut(s: &str, scale: f32) -> f32 {
        crate::lettres::largeur(s, Self::corps(scale), 0, |c| glyph(c).adv * Self::font_k(scale))
    }
    /// Un petit dessin de neuf points de cote.
    pub fn dessin(&mut self, x: f32, y: f32, cote: f32, d: &[&'static str; 9], color: [f32; 4]) {
        let n = cote.round().max(4.0) as u16;
        if d.iter().any(|l| l.contains('o')) {
            let c = [color[0] * 0.55, color[1] * 0.55, color[2] * 0.55, color[3]];
            self.poser_case(x.round(), y.round(), crate::lettres::dessin(d, false, n), c);
        }
        self.poser_case(x.round(), y.round(), crate::lettres::dessin(d, true, n), color);
    }
    /// Un grand titre.
    pub fn title(&mut self, x: f32, y: f32, scale: f32, s: &str, color: [f32; 4]) {
        self.ecrire(x, y, scale, 2, s, color);
    }
    fn ecrire(&mut self, x: f32, y: f32, scale: f32, graisse: u8, s: &str, color: [f32; 4]) {
        let s = &*crate::langue::tr(s);
        let x = x.round();
        if color[0].max(color[1]).max(color[2]) > 0.45 {
            self.ligne(x, y + (scale * 0.45).round().max(1.0), scale, graisse, s, [0.0, 0.0, 0.0, 0.42 * color[3]]);
        }
        self.ligne(x, y, scale, graisse, s, color);
    }

    /// Un dessin de la page des lettres, a sa place.
    fn poser_case(&mut self, x: f32, y: f32, c: crate::lettres::Case, color: [f32; 4]) {
        self.quad(x, y, c.w, c.h, c.uv, color);
    }
    /// Les quatre coins d'un rectangle, chacun le meme quart de disque, retourne.
    fn coins(&mut self, x: f32, y: f32, w: f32, h: f32, c: crate::lettres::Case, color: [f32; 4]) {
        let [u0, v0, u1, v1] = c.uv;
        for (x, y, uv) in [(x, y, [u0, v0, u1, v1]), (x + w - c.w, y, [u1, v0, u0, v1]), (x + w - c.w, y + h - c.h, [u1, v1, u0, v0]), (x, y + h - c.h, [u0, v1, u1, v0])] {
            self.quad(x, y, c.w, c.h, uv, color);
        }
    }
    /// Un rectangle aux coins ronds.
    pub fn rond(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, color: [f32; 4]) {
        let (x, y, w, h) = (x.round(), y.round(), w.round(), h.round());
        let r = r.min(w / 2.0).min(h / 2.0).floor();
        if r < 1.0 {
            return self.rect(x, y, w, h, color);
        }
        self.coins(x, y, w, h, crate::lettres::coin(r as u16), color);
        self.rect(x + r, y, w - 2.0 * r, r, color);
        self.rect(x, y + r, w, h - 2.0 * r, color);
        self.rect(x + r, y + h - r, w - 2.0 * r, r, color);
    }
    /// Son contour, epais de `t` pixels, en dedans.
    pub fn contour(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, t: f32, color: [f32; 4]) {
        let (x, y, w, h, t) = (x.round(), y.round(), w.round(), h.round(), t.round().max(1.0));
        let r = r.min(w / 2.0).min(h / 2.0).floor();
        if r >= 1.0 {
            self.coins(x, y, w, h, crate::lettres::arc(r as u16, t), color);
        }
        let v = r.max(t);
        self.rect(x + r, y, w - 2.0 * r, t, color);
        self.rect(x + r, y + h - t, w - 2.0 * r, t, color);
        self.rect(x, y + v, t, h - 2.0 * v, color);
        self.rect(x + w - t, y + v, t, h - 2.0 * v, color);
    }
    /// L'ombre douce d'un panneau, qui deborde de `r` pixels.
    pub fn ombre(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, a: f32) {
        let r = r.floor().max(2.0);
        let (x, y, w, h) = (x.round(), y.round(), w.round(), h.round());
        let n = [0.0, 0.0, 0.0, a];
        self.coins(x - r, y - r, w + 2.0 * r, h + 2.0 * r, crate::lettres::ombre(r as u16), n);
        // Les bords s'effacent comme les coins : au carre, en quatre pas.
        for k in 0..4 {
            let (a0, a1) = (k as f32 / 4.0, (k + 1) as f32 / 4.0);
            let (c0, c1) = ([0.0, 0.0, 0.0, a * (1.0 - a0) * (1.0 - a0)], [0.0, 0.0, 0.0, a * (1.0 - a1) * (1.0 - a1)]);
            let (d0, d) = (r * a0, r / 4.0);
            self.gradient(x, y - d0 - d, w, d, [c1, c1, c0, c0]);
            self.gradient(x, y + h + d0, w, d, [c0, c0, c1, c1]);
            self.gradient(x - d0 - d, y, d, h, [c1, c0, c0, c1]);
            self.gradient(x + w + d0, y, d, h, [c0, c1, c1, c0]);
        }
    }
    /// Une icone de l'interface, dans un carre de `cote` pixels.
    pub fn icone(&mut self, x: f32, y: f32, cote: f32, quoi: crate::lettres::Icone, color: [f32; 4]) {
        let c = crate::lettres::icone(quoi, cote.round().max(4.0) as u16);
        self.poser_case(x.round(), y.round(), c, color);
    }
}
