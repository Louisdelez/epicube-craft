//! Pour les essais : dessine une scene sans carte graphique, afin de la juger d'un coup d'oeil sans lancer le jeu.
use crate::gfx::Vtx;
use crate::atlas::AT;
use glam::{Mat4, Vec3, Vec4};

/// L'atlas tel que la carte l'aurait, une fois ces sommets faits.
pub struct Feuille(Vec<u8>, Vec<u8>);
impl Feuille {
    pub fn neuve() -> Feuille {
        Feuille::de(crate::atlas::build())
    }
    /// Avec les objets et les betes que cette image porte deja.
    pub fn de(img: crate::atlas::Img) -> Feuille {
        let mut px = img.0;
        for e in crate::pages::prendre() {
            let l = ((e.niveaux[0].len() / 4) as f32).sqrt() as usize;
            let haut = (e.page + 1) * AT * AT * 4;
            if px.len() < haut {
                px.resize(haut, 255);
            }
            for y in 0..l {
                let a = ((e.page * AT + e.y + y) * AT + e.x) * 4;
                px[a..a + l * 4].copy_from_slice(&e.niveaux[0][y * l * 4..(y + 1) * l * 4]);
            }
        }
        let cote = crate::lettres::PAGE;
        let mut lettres = vec![0; cote * cote];
        crate::lettres::tout_renvoyer();
        if let Some((y, l)) = crate::lettres::a_envoyer() {
            lettres[y * cote..][..l.len()].copy_from_slice(&l);
        }
        Feuille(px, lettres)
    }
}

pub struct Planche {
    pub l: usize,
    pub h: usize,
    pub px: Vec<[f32; 3]>,
    loin: Vec<f32>,
}
impl Planche {
    pub fn neuve(l: usize, h: usize, fond: [f32; 3]) -> Planche {
        Planche { l, h, px: vec![fond; l * h], loin: vec![0.0; l * h] }
    }
    /// Des triangles ; `ecrit` : ils cachent ce qui est derriere.
    pub fn dessiner(&mut self, atlas: &Feuille, vp: &Mat4, v: &[Vtx], ecrit: bool) {
        // Ce qui passe derriere l'oeil se coupe au ras de l'objectif.
        const RAS: f32 = 0.06;
        let mut v: Vec<Vtx> = v.to_vec();
        let mut k = 0;
        while k + 3 <= v.len() {
            let t = [v[k], v[k + 1], v[k + 2]];
            let w = t.map(|s| (*vp * Vec3::from(s.pos).extend(1.0)).w);
            k += 3;
            if w.iter().all(|w| *w >= RAS) || w.iter().all(|w| *w < RAS) {
                continue;
            }
            let mut l: Vec<Vtx> = Vec::new();
            for i in 0..3 {
                let (a, b, wa, wb) = (t[i], t[(i + 1) % 3], w[i], w[(i + 1) % 3]);
                if wa >= RAS {
                    l.push(a);
                }
                if (wa >= RAS) != (wb >= RAS) {
                    let f = (RAS * 1.001 - wa) / (wb - wa);
                    let m = |x: f32, y: f32| x + (y - x) * f;
                    l.push(Vtx { pos: std::array::from_fn(|k| m(a.pos[k], b.pos[k])), uv: std::array::from_fn(|k| m(a.uv[k], b.uv[k])), color: std::array::from_fn(|k| m(a.color[k] as f32, b.color[k] as f32) as u8), ..a });
                }
            }
            for i in 1..l.len().saturating_sub(1) {
                v.extend([l[0], l[i], l[i + 1]]);
            }
        }
        for t in v.chunks_exact(3) {
            let p: [Vec4; 3] = std::array::from_fn(|k| *vp * Vec3::from(t[k].pos).extend(1.0));
            if p.iter().any(|q| q.w < RAS) {
                continue;
            }
            let e: [Vec3; 3] = std::array::from_fn(|k| Vec3::new((p[k].x / p[k].w * 0.5 + 0.5) * self.l as f32, (0.5 - p[k].y / p[k].w * 0.5) * self.h as f32, 1.0 / p[k].w));
            let aire = (e[1].x - e[0].x) * (e[2].y - e[0].y) - (e[1].y - e[0].y) * (e[2].x - e[0].x);
            if aire.abs() < 1e-6 {
                continue;
            }
            let b = |f: fn(f32, f32) -> f32, g: fn(&Vec3) -> f32| f(f(g(&e[0]), g(&e[1])), g(&e[2]));
            let (x0, x1) = (b(f32::min, |q| q.x).max(0.0) as usize, (b(f32::max, |q| q.x).ceil().max(0.0) as usize).min(self.l));
            let (y0, y1) = (b(f32::min, |q| q.y).max(0.0) as usize, (b(f32::max, |q| q.y).ceil().max(0.0) as usize).min(self.h));
            for y in y0..y1 {
                for x in x0..x1 {
                    let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                    let bord = |a: usize, c: usize| ((e[c].x - e[a].x) * (fy - e[a].y) - (e[c].y - e[a].y) * (fx - e[a].x)) / aire;
                    let w = [bord(1, 2), bord(2, 0), bord(0, 1)];
                    if w.iter().any(|w| *w < 0.0) {
                        continue;
                    }
                    let z = w[0] * e[0].z + w[1] * e[1].z + w[2] * e[2].z;
                    let i = y * self.l + x;
                    if z < self.loin[i] {
                        continue;
                    }
                    let q: [f32; 3] = std::array::from_fn(|k| w[k] * e[k].z / z);
                    let u = |k: usize| (0..3).map(|j| q[j] * t[j].uv[k]).sum::<f32>();
                    let c: [f32; 4] = std::array::from_fn(|k| (0..3).map(|j| q[j] * t[j].color[k] as f32).sum::<f32>() / 255.0);
                    let i4 = if u(1) >= crate::lettres::V { 0 } else { 4 * (((u(1) * AT as f32) as usize) * AT + ((u(0) * AT as f32) as usize).min(AT - 1)) };
                    let m: [u8; 4] = if u(1) >= crate::lettres::V {
                        let cote = crate::lettres::PAGE;
                        let (x, y) = ((u(0) * cote as f32) as usize, ((u(1) - crate::lettres::V) * cote as f32) as usize);
                        [255, 255, 255, atlas.1.get(y * cote + x.min(cote - 1)).copied().unwrap_or(255)]
                    } else {
                        std::array::from_fn(|k| atlas.0.get(i4 + k).copied().unwrap_or(255))
                    };
                    let a = c[3] * m[3] as f32 / 255.0;
                    if a < 0.01 {
                        continue;
                    }
                    for k in 0..3 {
                        self.px[i][k] = self.px[i][k] * (1.0 - a) + c[k] * m[k] as f32 / 255.0 * a;
                    }
                    if ecrit {
                        self.loin[i] = z;
                    }
                }
            }
        }
    }
    /// Une fenetre entiere, telle qu'elle s'affiche : ses rectangles dans l'ordre, et les scenes la ou elles sont.
    pub fn fenetre(&mut self, atlas: &Feuille, u: &crate::ui::Ui) {
        let plat = Mat4::IDENTITY;
        let mut de = 0;
        let trait_ = |s: &mut Planche, a: usize, b: usize| {
            let v: Vec<Vtx> = u.v[a..b].iter().map(|v| Vtx { pos: [v.pos[0], v.pos[1], 0.0], uv: v.uv, color: v.color.map(|c| (c.clamp(0.0, 1.0) * 255.0) as u8), ..bytemuck::Zeroable::zeroed() }).collect();
            s.loin.fill(0.0);
            s.dessiner(atlas, &plat, &v, false);
        };
        for (r, d) in u.vues.iter().zip(&u.demandes) {
            trait_(self, de, r.start as usize);
            de = r.end as usize;
            let [x, y, l, h] = d.rect.map(|x| x as usize);
            let mut p = Planche::neuve(l, h, d.fond);
            for v in d.lots.iter().map(|l| &*l.plein).chain([&d.vif]) {
                p.dessiner(atlas, &d.vp, v, true);
            }
            for v in d.lots.iter().map(|l| &*l.clair).chain([&d.vif_clair]) {
                p.dessiner(atlas, &d.vp, v, false);
            }
            for j in 0..h.min(self.h.saturating_sub(y)) {
                for i in 0..l.min(self.l.saturating_sub(x)) {
                    self.px[(y + j) * self.l + x + i] = p.px[j * l + i];
                }
            }
        }
        trait_(self, de, u.v.len());
    }
    /// Met plusieurs planches cote a cote, dans un fichier.
    pub fn ecrire(l: &[Planche], par: usize, ou: &str) {
        let (w, h) = (l[0].l, l[0].h);
        let lignes = l.len().div_ceil(par);
        let mut out = format!("P6\n{} {}\n255\n", w * par, h * lignes).into_bytes();
        for y in 0..h * lignes {
            for x in 0..w * par {
                let c = l.get(y / h * par + x / w).map_or([0.0; 3], |p| p.px[y % h * w + x % w]);
                out.extend(c.map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8));
            }
        }
        std::fs::write(ou, out).unwrap();
    }
}
