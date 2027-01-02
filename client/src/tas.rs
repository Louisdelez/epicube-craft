//! Les tas (voir `shared::portage`, docs/plan-portage.md) : on les voit par terre, a la taille de ce qu'ils pesent ; un clic gauche en prend,
//! un clic droit y verse, ou redresse ce qui est entier.
use super::*;
use shared::items::Stack;
use shared::portage as pt;

/// Celui que l'on vise : sa case (du monde), ce que c'est.
#[derive(Clone, Copy)]
pub struct Vise {
    pub ou: [i32; 3],
    pub de: Stack,
    pub kg: f64,
}
/// De quoi il a l'air.
#[derive(Clone, Copy, PartialEq)]
enum Allure {
    /// Un talus de terre, de sable, de grain.
    Meuble,
    /// Le meme, avec des eclats.
    Roche,
    /// Des buches, des planches.
    Bois,
}
fn allure(de: &Stack) -> Allure {
    let b = de.id as B;
    if blocks::is_block_item(de.id) {
        if shared::woods::of(b).is_some() {
            return Allure::Bois;
        }
        if matches!(sounds::material(b).0, "herbe" | "terre" | "sable" | "gravier" | "neige" | "laine") {
            return Allure::Meuble;
        }
    }
    Allure::Roche
}
/// Sa peau : la tuile d'un bloc plein, sinon la couleur de sa matiere, unie.
#[derive(Clone, Copy)]
struct Peau {
    tuile: Option<(f32, f32)>,
    c: [f32; 3],
}
fn peau(de: &Stack) -> Peau {
    let b = de.id as B;
    if blocks::is_block_item(de.id) && matches!(shape(b), Shape::Cube) && blocks::opaque(b) {
        return Peau { tuile: Some(atlas::tile_uv(blocks::tile(b, 0, 4))), c: [1.0; 3] };
    }
    let c = shared::sortes::du_stack(&Stack { n: 1, ..*de }).map_or([168, 160, 150], |c| pieces::teinte(&c));
    Peau { tuile: None, c: c.map(|v| v as f32 / 255.0) }
}
impl Peau {
    fn point(&self, pos: Vec3, uv: [f32; 2], ombre: f32, light: [u8; 4]) -> Vtx {
        let uv = self.tuile.map_or(Ui::white(), |(u, v)| [u + uv[0].clamp(0.01, 0.99) / 32.0, v + uv[1].clamp(0.01, 0.99) / 32.0]);
        let [r, g, b] = self.c.map(|c| (c * ombre * 255.0) as u8);
        Vtx { pos: pos.to_array(), uv, color: [r, g, b, 255], light, tint: gfx::NO_TINT }
    }
}
fn hasard(g: &mut u32) -> f32 {
    *g ^= *g << 13;
    *g ^= *g >> 17;
    *g ^= *g << 5;
    (*g >> 8) as f32 / (1u32 << 24) as f32
}
/// La tuile posee sur ce triangle par l'axe qu'il regarde, trente-deux points au metre, sans l'etirer sur les pentes.
fn a_plat(t: [Vec3; 3]) -> [[f32; 2]; 3] {
    let n = (t[1] - t[0]).cross(t[2] - t[0]).abs();
    let uv = t.map(|q| if n.y >= n.x && n.y >= n.z { [q.x, q.z] } else if n.x >= n.z { [q.z, -q.y] } else { [q.x, -q.y] });
    let bas = [0, 1].map(|k| uv.iter().map(|p| p[k]).fold(f32::MAX, f32::min));
    let large = [0, 1].map(|k| uv.iter().map(|p| p[k]).fold(f32::MIN, f32::max) - bas[k]);
    let e = (0.96 / large[0].max(large[1]).max(1e-6)).min(1.0);
    // Il commence ou la tuile en est, sauf s'il en deborderait.
    let debut = [0, 1].map(|k| {
        let d = bas[k].rem_euclid(1.0);
        if e < 1.0 || d + large[k] > 0.99 { (d * (0.99 - large[k] * e).max(0.0) * 32.0).floor() / 32.0 } else { d }
    });
    uv.map(|p| [(p[0] - bas[0]) * e + debut[0], (p[1] - bas[1]) * e + debut[1]])
}
/// Un talus : un pied qui s'etale, des flancs, un dos rond ; la lumiere y glisse sans facette. `dessous` : sa panse, quand on le porte.
fn talus(out: &mut Vec<Vtx>, at: Vec3, [r, h]: [f32; 2], dessous: f32, peau: Peau, graine: u32, light: [u8; 4]) {
    const N: usize = 20;
    const RANGS: [(f32, f32); 8] = [(0.0, -1.0), (0.62, -0.72), (1.0, 0.0), (0.90, 0.14), (0.77, 0.36), (0.59, 0.61), (0.38, 0.83), (0.17, 0.965)];
    let d0 = if dessous > 0.0 { 0 } else { 2 };
    let mut g = graine | 1;
    // De larges bosses, puis un rien de travers a chaque point.
    let bosses: Vec<(f32, f32)> = (0..3).map(|k| (hasard(&mut g) * std::f32::consts::TAU, [0.075, 0.05, 0.03][k])).collect();
    let mut p = Vec::with_capacity(RANGS.len() * N + 1);
    for (k, (x, y)) in RANGS.iter().enumerate() {
        for i in 0..N {
            let a = (i as f32 + (k % 2) as f32 * 0.5) / N as f32 * std::f32::consts::TAU;
            let e = 1.0 + bosses.iter().enumerate().map(|(q, (f, m))| ((q + 2) as f32 * a + f + *y).sin() * m).sum::<f32>() + (hasard(&mut g) - 0.5) * 0.05;
            let haut = if *y < 0.0 { y * dessous } else { h * y * (0.965 + 0.07 * hasard(&mut g)) };
            p.push(Vec3::new(a.cos() * r * x * e, if k == 2 { 0.002 } else { haut }, a.sin() * r * x * e));
        }
    }
    p.push(Vec3::new(0.0, h, 0.0));
    let cime = p.len() - 1;
    let q = |k: usize, i: usize| k * N + i % N;
    let mut tris: Vec<[usize; 3]> = Vec::new();
    for k in d0..RANGS.len() - 1 {
        for i in 0..N {
            // Un anneau sur deux est decale d'un demi-pas : les triangles alternent.
            let (a, b, c, e) = (q(k, i), q(k, i + 1), q(k + 1, i), q(k + 1, i + 1));
            tris.extend(if k % 2 == 0 { [[a, b, c], [b, e, c]] } else { [[a, b, e], [a, e, c]] });
        }
    }
    tris.extend((0..N).map(|i| [q(RANGS.len() - 1, i), q(RANGS.len() - 1, i + 1), cime]));
    let mut nor = vec![Vec3::ZERO; p.len()];
    for t in &mut tris {
        let [a, b, c] = t.map(|i| p[i]);
        let n = (b - a).cross(c - a);
        let n = if n.dot((a + b + c) / 3.0 - Vec3::Y * h * 0.3) < 0.0 {
            t.swap(1, 2);
            -n
        } else {
            n
        };
        t.iter().for_each(|i| nor[*i] += n);
    }
    for t in &tris {
        let uv = a_plat(t.map(|i| p[i]));
        for (k, i) in t.iter().enumerate() {
            out.push(peau.point(at + p[*i], uv[k], pieces::ombre(nor[*i].normalize_or_zero()), light));
        }
    }
}
/// Un eclat de roche : un caillou a facettes, jamais un cube.
fn eclat(out: &mut Vec<Vtx>, at: Vec3, r: Vec3, peau: Peau, g: &mut u32, light: [u8; 4]) {
    let t = (1.0 + 5f32.sqrt()) / 2.0;
    let base = [[-1.0, t, 0.0], [1.0, t, 0.0], [-1.0, -t, 0.0], [1.0, -t, 0.0], [0.0, -1.0, t], [0.0, 1.0, t], [0.0, -1.0, -t], [0.0, 1.0, -t], [t, 0.0, -1.0], [t, 0.0, 1.0], [-t, 0.0, -1.0], [-t, 0.0, 1.0]];
    const FACES: [[usize; 3]; 20] = [
        [0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8],
        [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1],
    ];
    let tour = Quat::from_euler(EulerRot::YXZ, hasard(g) * 6.0, hasard(g) * 6.0, hasard(g) * 6.0);
    let plat = Vec3::new(1.0, 0.55 + 0.35 * hasard(g), 0.75 + 0.25 * hasard(g));
    let p = base.map(|q| tour * (Vec3::from(q) / 1.9 * plat * (0.8 + 0.4 * hasard(g))) * r);
    let (du, dv) = (hasard(g), hasard(g));
    for f in FACES {
        let [a, b, c] = f.map(|i| p[i]);
        let n = (b - a).cross(c - a).normalize_or_zero();
        let (b, c, n) = if n.dot(a + b + c) < 0.0 { (c, b, -n) } else { (b, c, n) };
        let uv = a_plat([a, b, c].map(|q| q + Vec3::new(du, dv, du)));
        for (q, uv) in [a, b, c].into_iter().zip(uv) {
            out.push(peau.point(at + q, uv, pieces::ombre(n), light));
        }
    }
}
/// Une buche couchee : dix pans, un peu de travers. `l` : la moitie de sa longueur ; `r` : son rayon ; `lacet` : ou elle pointe.
fn buche(out: &mut Vec<Vtx>, at: Vec3, l: f32, r: f32, lacet: f32, peau: Peau, light: [u8; 4]) {
    const N: usize = 10;
    let base = yaw_basis(lacet);
    let mut quad = |p: [Vec3; 4], n: Vec3, uv: [[f32; 2]; 4]| {
        for k in [0, 1, 2, 0, 2, 3] {
            out.push(peau.point(p[k], uv[k], pieces::ombre(n), light));
        }
    };
    let rond = |i: usize| {
        let a = i as f32 / N as f32 * std::f32::consts::TAU;
        base[0] * (a.cos() * r) + base[1] * (a.sin() * r)
    };
    for i in 0..N {
        let (a, b, z) = (rond(i), rond(i + 1), base[2] * l);
        let (u, v) = (i as f32 / N as f32, (i + 1) as f32 / N as f32);
        quad([at + a - z, at + b - z, at + b + z, at + a + z], (a + b).normalize_or_zero(), [[u, 0.0], [v, 0.0], [v, 1.0], [u, 1.0]]);
        for s in [1.0, -1.0] {
            let c = at + z * s;
            quad([c, c + a, c + b, c], base[2] * s, [[0.5, 0.5], [0.5 + a.y / r * 0.4, 0.2], [0.5 + b.y / r * 0.4, 0.3], [0.5, 0.5]]);
        }
    }
}
/// Un morceau de cette charge, dans la boite qu'il tient (moities de ses cotes) : de quoi remplir une caisse. `k` les fait differer.
pub(crate) fn morceau(out: &mut Vec<Vtx>, at: Vec3, m: Vec3, de: &Stack, k: u32, light: [u8; 4]) {
    let mut g = k.wrapping_mul(2_654_435_761) | 1;
    let (p, a) = (peau(de), allure(de));
    match a {
        Allure::Bois => buche(out, at, m.x.max(m.z), m.y.min(m.x).min(m.z) * 0.98, if m.x > m.z { std::f32::consts::FRAC_PI_2 } else { 0.0 }, p, light),
        Allure::Roche => eclat(out, at, m * 1.12, p, &mut g, light),
        // La terre, le sable : les morceaux se fondent.
        Allure::Meuble => eclat(out, at, m * 1.42, p, &mut g, light),
    }
}
/// Est-ce que cela coule, comme la terre et le sable : dans une caisse, une seule masse.
pub(crate) fn coule(de: &Stack) -> bool {
    allure(de) == Allure::Meuble
}
/// La terre, le sable, dans une caisse : une seule masse, qui coule, s'etale d'un bord a l'autre et garde un peu de pente.
#[derive(Clone)]
pub(crate) struct Nappe {
    lo: Vec3,
    pas: [f32; 2],
    n: [usize; 2],
    /// Un tonneau : ses bords suivent le cercle.
    rond: bool,
    /// Ce qui est dessous, puis son epaisseur, a chaque noeud.
    bas: Vec<f32>,
    haut: Vec<f32>,
}
impl Nappe {
    /// `l` : les places de ses morceaux (le milieu de leur fond, la moitie de leurs cotes) ; `lo`, `hi` : le creux ; `m` : la longueur d'un
    /// metre ; `sous` : une autre masse, deja la.
    pub(crate) fn couler(l: &[(Vec3, Vec3)], lo: Vec3, hi: Vec3, rond: bool, m: f32, sous: Option<&Nappe>) -> Nappe {
        let n = [hi.x - lo.x, hi.z - lo.z].map(|x| ((x / m * 32.0).round() as usize).clamp(4, 64));
        let pas = [(hi.x - lo.x) / n[0] as f32, (hi.z - lo.z) / n[1] as f32];
        let t = (n[0] + 1) * (n[1] + 1);
        let bas = sous.filter(|s| s.haut.len() == t).map_or(vec![0.0; t], |s| s.bas.iter().zip(&s.haut).map(|(a, b)| a + b).collect());
        let mut haut = vec![0.0f32; t];
        for (o, d) in l {
            let bornes = |c: f32, d: f32, lo: f32, pas: f32, n: usize| {
                let (a, b) = (((c - d - lo) / pas).ceil().max(0.0) as usize, ((c + d - lo) / pas).floor().max(0.0) as usize);
                if a <= b { (a.min(n), b.min(n)) } else { let q = (((c - lo) / pas).round().max(0.0) as usize).min(n); (q, q) }
            };
            let ((i0, i1), (k0, k1)) = (bornes(o.x, d.x, lo.x, pas[0], n[0]), bornes(o.z, d.z, lo.z, pas[1], n[1]));
            let e = 8.0 * d.x * d.y * d.z / (pas[0] * pas[1] * ((i1 - i0 + 1) * (k1 - k0 + 1)) as f32);
            for k in k0..=k1 {
                for i in i0..=i1 {
                    haut[k * (n[0] + 1) + i] += e;
                }
            }
        }
        // Les noeuds hors du cercle n'ont rien ; leur part va aux autres.
        let dedans: Vec<bool> = (0..t).map(|a| {
            let (x, z) = ((a % (n[0] + 1)) as f32 / n[0] as f32 * 2.0 - 1.0, (a / (n[0] + 1)) as f32 / n[1] as f32 * 2.0 - 1.0);
            !rond || x.hypot(z) < 1.0 + 2.0 / n[0] as f32
        }).collect();
        let volume: f32 = haut.iter().sum();
        haut.iter_mut().zip(&dedans).for_each(|(h, d)| *h = if *d { *h } else { 0.0 });
        // (Les noeuds du bord ne couvrent qu'une demi-maille : l'ensemble garde son volume.)
        let k = volume / haut.iter().sum::<f32>().max(1e-9) * dedans.iter().filter(|d| **d).count() as f32 / ((n[0] * n[1]) as f32 * if rond { std::f32::consts::FRAC_PI_4 } else { 1.0 });
        haut.iter_mut().for_each(|h| *h *= k);
        for tour in 0..160 {
            for k in 0..=n[1] {
                for i in 0..=n[0] {
                    let a = k * (n[0] + 1) + i;
                    for (b, p) in [(a + 1, pas[0]), (a + n[0] + 1, pas[1])].into_iter().enumerate().filter(|(q, _)| if *q == 0 { i < n[0] } else { k < n[1] }).map(|x| x.1) {
                        if !dedans[a] || !dedans[b] {
                            continue;
                        }
                        let ecart = bas[a] + haut[a] - bas[b] - haut[b];
                        let trop = ecart.abs() - p * 0.30;
                        if trop > 0.0 {
                            let (de, vers) = if ecart > 0.0 { (a, b) } else { (b, a) };
                            let q = (trop * if tour < 120 { 0.4 } else { 0.2 }).min(haut[de]);
                            haut[de] -= q;
                            haut[vers] += q;
                        }
                    }
                }
            }
        }
        let grain = pas[0].min(pas[1]);
        for (i, h) in haut.iter_mut().enumerate() {
            let mut g = (i as u32 + 7).wrapping_mul(2_654_435_761) | 1;
            hasard(&mut g);
            *h = (*h + (hasard(&mut g) - 0.5) * (0.30 * grain).min(*h)).max(0.0);
        }
        Nappe { lo, pas, n, rond, bas, haut }
    }
    fn noeud(&self, i: usize, k: usize) -> (Vec3, f32) {
        let a = k.min(self.n[1]) * (self.n[0] + 1) + i.min(self.n[0]);
        let (rx, rz) = (self.pas[0] * self.n[0] as f32 / 2.0, self.pas[1] * self.n[1] as f32 / 2.0);
        let (x, z) = (i as f32 * self.pas[0] - rx, k as f32 * self.pas[1] - rz);
        // (Au bord d'un tonneau, le noeud revient contre les douves.)
        let s = if self.rond { 1.0 / (x / rx).hypot(z / rz).max(1.0) } else { 1.0 };
        (self.lo + Vec3::new(rx + x * s, self.bas[a] + self.haut[a], rz + z * s), self.haut[a])
    }
    pub(crate) fn dessiner(&self, out: &mut Vec<Vtx>, de: &Stack, m: f32, light: [u8; 4]) {
        let (peau, [nx, nz]) = (peau(de), self.n);
        let mince = self.pas[0].min(self.pas[1]) * 0.12;
        let normale = |i: usize, k: usize| {
            let (a, b) = (self.noeud(i.saturating_sub(1), k).0, self.noeud((i + 1).min(nx), k).0);
            let (c, d) = (self.noeud(i, k.saturating_sub(1)).0, self.noeud(i, (k + 1).min(nz)).0);
            (d - c).cross(b - a).normalize_or(Vec3::Y)
        };
        let mut tri = |p: [Vec3; 3], n: [Vec3; 3]| {
            let uv = a_plat(p.map(|q| q / m));
            for k in 0..3 {
                out.push(peau.point(p[k], uv[k], pieces::ombre(n[k]), light));
            }
        };
        for k in 0..nz {
            for i in 0..nx {
                let c = [(i, k), (i, k + 1), (i + 1, k + 1), (i + 1, k)];
                let q = c.map(|(i, k)| self.noeud(i, k));
                if q.iter().all(|q| q.1 < mince) {
                    continue;
                }
                let n = c.map(|(i, k)| normale(i, k));
                tri([q[0].0, q[1].0, q[2].0], [n[0], n[1], n[2]]);
                tri([q[0].0, q[2].0, q[3].0], [n[0], n[2], n[3]]);
                // Ses bords, contre la caisse ou coupes net.
                for (bord, a, b, n) in [(k == 0, q[3], q[0], -Vec3::Z), (k + 1 == nz, q[1], q[2], Vec3::Z), (i == 0, q[0], q[1], -Vec3::X), (i + 1 == nx, q[2], q[3], Vec3::X)] {
                    if bord {
                        let pied = |x: (Vec3, f32)| x.0 - Vec3::Y * x.1;
                        tri([a.0, pied(a), pied(b)], [n; 3]);
                        tri([a.0, pied(b), b.0], [n; 3]);
                    }
                }
            }
        }
    }
    /// Ou ce rayon la touche.
    pub(crate) fn toucher(&self, oeil: Vec3, vers: Vec3) -> Option<f32> {
        let hi = self.lo + Vec3::new(self.pas[0] * self.n[0] as f32, self.bas.iter().zip(&self.haut).map(|(a, b)| a + b).fold(0.0, f32::max), self.pas[1] * self.n[1] as f32);
        let (t0, t1) = ((self.lo - oeil) / vers, (hi - oeil) / vers);
        let (entre, sort) = (t0.min(t1).max_element().max(0.0), t0.max(t1).min_element());
        if entre > sort {
            return None;
        }
        (0..=96).map(|k| entre + (sort - entre) * k as f32 / 96.0).find(|t| {
            let p = oeil + vers * *t - self.lo;
            let (i, k) = ((p.x / self.pas[0]).round().max(0.0) as usize, (p.z / self.pas[1]).round().max(0.0) as usize);
            let (q, h) = self.noeud(i.min(self.n[0]), k.min(self.n[1]));
            h > 0.0 && p.y <= q.y - self.lo.y + 1e-3 && p.y >= q.y - self.lo.y - h - 1e-3
        })
    }
}
/// Une charge dans la main : son petit tas, dans un cube de `taille`.
pub fn en_main(out: &mut Vec<Vtx>, origin: Vec3, basis: [Vec3; 3], taille: f32, st: &Stack, light: [u8; 4]) {
    let (de, kg) = pt::matiere(st);
    let mut l = Vec::new();
    let kg = kg.clamp(12.0, 60.0);
    dessiner_porte(&mut l, Vec3::ZERO, &de, kg, de.id, light, 1.0, true);
    let ([r, h], haut) = (pt::talus(&de, kg).map(|v| v as f32), allure(&de) == Allure::Bois);
    let k = taille / (2.0 * if haut { 0.5 } else { r.max(h) }).max(0.05);
    for mut q in l {
        let p = (Vec3::from(q.pos) - Vec3::Y * h * 0.5) * k;
        q.pos = (origin + basis[0] * p.x + basis[1] * p.y + basis[2] * p.z).to_array();
        out.push(q);
    }
}
/// Ce que l'on reconnait couche par terre : un objet, une barque, une enclume, un meuble. Un bloc de matiere, lui, y est en morceaux.
fn se_reconnait(id: shared::items::Id) -> bool {
    !shared::blocks::is_block_item(id) || items3d::mince(id) || shared::apport::meuble_de(id)
}
/// Combien il y a la de choses entieres. None : du vrac, des morceaux.
fn entieres(de: &Stack, kg: f64) -> Option<usize> {
    if de.id == shared::apport::LOT || pt::lourd(de) && !se_reconnait(de.id) {
        return None;
    }
    let n = kg / shared::pesee::kilos(de).max(1e-3);
    ((n - n.round()).abs() < 0.02 * n.max(1.0) && n >= 0.98).then_some(n.round() as usize)
}
/// Dessine ce tas ; `at` : le milieu du bas de sa case ; `large` : le plus large qu'il puisse etre (celui d'une charrette tient dans sa caisse).
pub(crate) fn dessiner(out: &mut Vec<Vtx>, at: Vec3, de: &Stack, kg: f64, graine: u32, light: [u8; 4], large: f32) {
    dessiner_porte(out, at, de, kg, graine, light, large, false);
}
/// `porte` : on le tient, son dessous se voit.
fn dessiner_porte(out: &mut Vec<Vtx>, at: Vec3, de: &Stack, kg: f64, graine: u32, light: [u8; 4], large: f32, porte: bool) {
    let vrai = pt::talus(de, kg).map(|v| v as f32);
    let serre = (large / vrai[0]).min(1.0);
    let [r, h] = vrai.map(|v| v * serre);
    let (peau, a) = (peau(de), allure(de));
    let mut g = graine.wrapping_mul(2_654_435_761) | 1;
    match a {
        Allure::Bois => {
            // Des buches couchees, en rangs croises : un rang de plus a chaque part du poids.
            let part = (vrai[1] / 0.86).powi(3);
            let serre = serre.min(large / 0.44);
            let n = ((part * 16.0).ceil() as usize).clamp(1, 16);
            let (long, e) = (0.86, 0.215);
            for k in 0..n {
                let (rang, i) = (k / 4, k % 4);
                let (x, travers) = (-0.33 + i as f32 * 0.22, rang % 2 == 1);
                let ou = Vec3::new(x + (hasard(&mut g) - 0.5) * 0.03, e * (rang as f32 * 0.9 + 0.5), (hasard(&mut g) - 0.5) * 0.06);
                let (ou, lacet) = if travers { (Vec3::new(ou.z, ou.y, ou.x), std::f32::consts::FRAC_PI_2) } else { (ou, 0.0) };
                buche(out, at + ou * serre, long / 2.0 * serre, e * 0.5 * serre, lacet + (hasard(&mut g) - 0.5) * 0.10, peau, light);
            }
        }
        _ => {
            talus(out, at, [r, h * if a == Allure::Roche { 0.78 } else { 0.96 }], if porte { h * 0.3 } else { 0.0 }, peau, g, light);
            if a == Allure::Roche {
                for k in 0..(4.0 + 9.0 * r) as usize {
                    let (t, d) = (k as f32 * 2.4 + hasard(&mut g), (k as f32 / (4.0 + 9.0 * r)).sqrt() * 0.95);
                    let y = h * 0.78 * (1.0 - d * d * 0.92);
                    eclat(out, at + Vec3::new(t.cos() * r * d, y, t.sin() * r * d), Vec3::splat(r * (0.17 + 0.13 * hasard(&mut g))), peau, &mut g, light);
                }
            }
        }
    }
}

impl App {
    pub(super) fn recevoir_les_tas(&mut self, list: Vec<([i32; 3], Option<(Stack, f32)>)>) {
        for (p, t) in list {
            match t {
                Some(t) => self.tas.insert(p, t),
                None => self.tas.remove(&p),
            };
        }
    }
    /// Le tas que l'on vise, s'il est devant le bloc vise.
    pub(super) fn viser_un_tas(&self, oeil: Vec3, dir: Vec3, portee: f32) -> Option<Vise> {
        let mur = self.target.map_or(portee, |(p, _)| ray_box(oeil, dir, p.as_vec3(), p.as_vec3() + Vec3::ONE).unwrap_or(portee)) + 0.02;
        self.tas.iter().filter_map(|(ou, (de, kg))| {
            let at = IVec3::from(self.loc_cell(*ou)).as_vec3() + Vec3::new(0.5, 0.0, 0.5);
            if at.distance_squared(oeil) > (portee + 2.0) * (portee + 2.0) {
                return None;
            }
            let [r, h] = pt::talus(de, *kg as f64).map(|v| v as f32);
            let r = entieres(de, *kg as f64).map_or(r, |_| r.max((shared::taille::boite(de)[0] as f32 * 0.5).min(0.5)));
            let k = Vec3::new(r * 0.82, 0.0, r * 0.82);
            let t = ray_box(oeil, dir, at - k, at + k + Vec3::Y * h.max(0.12) * 0.85)?;
            (t < mur.min(portee)).then_some((t, Vise { ou: *ou, de: *de, kg: *kg as f64 }))
        }).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
    }
    /// Un tas de cette sorte est-il a quelques pas ?
    pub(super) fn tas_proche(&self, f: fn(B) -> bool) -> bool {
        self.tas.iter().any(|(ou, (de, _))| f(de.id as B) && IVec3::from(self.loc_cell(*ou)).as_vec3().distance(self.pos) < 9.0)
    }
    /// La charge que l'on tient : de quoi, combien.
    fn charge_tenue(&self) -> Option<(Stack, f64)> {
        self.inv.get(self.sel).copied().flatten().as_ref().and_then(pt::divise)
    }
    /// Les gestes sur un tas. Vrai : le clic est pour lui.
    pub(super) fn toucher_un_tas(&mut self, inp: &Input) -> bool {
        let geste = |s: &mut Self, target, hit, geste| {
            s.use_cd = 0.3;
            s.swing = SWING;
            s.net.send(ClientMsg::Tas { target, hit, geste });
        };
        // Les mains aux brancards : on y pellette le tas vise, on verse le tout ou l'on vise.
        if self.brancards.is_some_and(|v| self.mobs.contains_key(&v)) {
            let (gauche, droit) = (inp.lmb_click || inp.lmb && self.use_cd <= 0.0, inp.rmb_click);
            let ici = match (self.tas_vise, self.target) {
                (Some(v), _) => Some((([v.ou[0], v.ou[1] - 1, v.ou[2]], v.ou), [128, 255, 128])),
                (None, Some((p, prev))) => {
                    let (b, _) = self.world.block(p.x, p.y, p.z);
                    let case = if shared::items::replaceable(b) { p } else { prev };
                    (!self.sert_a_la_main(b)).then(|| ((self.abs_cell(p.to_array()), self.abs_cell(case.to_array())), self.hit))
                }
                _ => None,
            };
            let Some((ou, hit)) = ici else { return false };
            (self.dig, self.dig_frac) = (None, None);
            if gauche && self.tas_vise.is_some() {
                geste(self, ou, hit, pt::CHARGER);
            } else if droit && self.sa_charge().is_some_and(|c| c.1 > 0.0) {
                geste(self, ou, hit, pt::BASCULER);
            } else if droit && self.tas_vise.is_none() {
                return false;
            }
            return true;
        }
        let Some(v) = self.tas_vise else {
            // Une charge en main se verse contre le bloc vise.
            let (Some((p, prev)), Some(_)) = (self.target, self.charge_tenue()) else { return false };
            let (b, _) = self.world.block(p.x, p.y, p.z);
            if !(inp.rmb_click || inp.rmb && self.use_cd <= 0.0) || !self.sneaking && self.sert_a_la_main(b) {
                return false;
            }
            let (contre, case) = if shared::items::replaceable(b) { (p, p) } else { (p, prev) };
            geste(self, (self.abs_cell(contre.to_array()), self.abs_cell(case.to_array())), self.hit, pt::VERSER);
            return true;
        };
        (self.dig, self.dig_frac) = (None, None);
        let sol = ([v.ou[0], v.ou[1] - 1, v.ou[2]], v.ou);
        if inp.lmb_click || inp.lmb && self.use_cd <= 0.0 {
            self.tas_pris = Some((v.de, self.clock));
            geste(self, sol, [128, 255, 128], pt::PRENDRE);
        } else if inp.rmb_click || inp.rmb && self.use_cd <= 0.0 {
            let porte = pt::porte(&self.inv, &v.de) > 0.0;
            let quoi = if porte && v.kg + 0.02 < pt::capacite(&v.de).max(shared::pesee::kilos(&v.de)) { pt::VERSER } else { pt::DRESSER };
            geste(self, sol, [128, 255, 128], quoi);
        }
        true
    }
    /// Ce que porte ce que l'on tient par les brancards : ce que c'est, combien, et le plus qu'elle porte.
    fn sa_charge(&self) -> Option<(mk::Espece, f64, f64)> {
        let v = self.brancards?;
        let k = self.mobs.get(&v)?.kind;
        Some((k, self.chargements.get(&v).map_or(0.0, |c| c.1 as f64), shared::rangement::du_vehicule(k)?.charge))
    }
    /// Ce que garde d'allure celui qui la mene, selon ce qu'elle porte et le sol sous sa roue.
    pub(super) fn allure_attelee(&self) -> f32 {
        let Some((k, kg, _)) = self.sa_charge() else { return 1.0 };
        let p = self.brancards.and_then(|v| self.mobs.get(&v)).map_or(self.pos, |m| m.shown) - Vec3::Y * 0.1;
        let sol = self.world.block_at(p);
        shared::roule::allure_attelee(k, kg, sol) as f32
    }
    /// Le tas que porte cette brouette, cette charrette, dans sa caisse.
    pub(super) fn dessiner_le_chargement(&self, out: &mut Vec<Vtx>, v: u32, m: &MobView) {
        let Some((Some(de), kg)) = self.chargements.get(&v).filter(|c| c.1 > 0.05) else { return };
        let (k, pied, pente) = (m.kind, m.shown, mk::pente_du_convoi(m.kind, m.state as i16) as f32);
        let ([y, z], large) = vehicules_bras::caisse(k);
        let p = vehicules_bras::essieu(k);
        let q = Vec3::new(0.0, p[0], p[1]) + Quat::from_rotation_x(-pente.to_radians()) * Vec3::new(0.0, y - p[0], z - p[1]);
        let base = yaw_basis(m.yaw);
        dessiner(out, pied + base[0] * q.x + base[1] * q.y + base[2] * q.z, de, *kg as f64, v, self.light_at(pied + Vec3::Y * 0.9), large);
    }
    /// Les deux mains sur les brancards, vues de ses yeux. Faux : on ne tient rien de tel.
    pub(super) fn mains_aux_brancards(&self, out: &mut Vec<Vtx>) -> bool {
        let Some(m) = self.brancards.filter(|_| self.riding.is_none()).and_then(|v| self.mobs.get(&v)) else { return false };
        let (e, p) = (vehicules_bras::essieu(m.kind), vehicules_bras::poignee(m.kind));
        let pente = mk::pente_du_convoi(m.kind, m.state as i16) as f32;
        let q = Vec3::new(0.0, e[0], e[1]) + Quat::from_rotation_x(-pente.to_radians()) * Vec3::new(0.0, p[1] - e[0], p[2] - e[1]);
        let (elle, moi) = (yaw_basis(m.yaw), yaw_basis(self.yaw));
        let l = self.light_at(self.pos + Vec3::Y * 1.4);
        for s in [-1.0f32, 1.0] {
            let main = m.shown + elle[0] * (p[0] * s) + elle[1] * q.y + elle[2] * q.z;
            let epaule = self.pos + Vec3::Y * 1.36 + moi[0] * (0.30 * s) - moi[2] * 0.06;
            let y = (epaule - main).normalize_or(Vec3::Y);
            let x = y.cross(moi[2]).normalize_or(moi[0]);
            let long = epaule.distance(main).min(0.95) / 2.0;
            for (over, grow) in [(false, 0.0), (true, 0.006)] {
                push_box(out, main + y * (long - 0.06), [x, y, x.cross(y)], Vec3::ZERO, Vec3::new(0.062 + grow, long + grow, 0.062 + grow), [255; 4], Tex::Faces(&skin::arm_rects(skin::OWN, over)), l);
            }
        }
        true
    }
    /// Un clic droit sur ce bloc l'ouvre ou l'actionne : la charge n'y va que baisse.
    fn sert_a_la_main(&self, b: B) -> bool {
        use shared::blocks::*;
        is_chest(b) || is_bed(b) || opens_by_hand(b) || is_button(b) || shared::jubako::is(b) || shared::apport::machine_de(b) || shape(b) == Shape::Gate || b == CRAFT || b == shared::apport::PIECE
    }
    /// Ce que l'on vient de prendre passe en main.
    pub(super) fn tenir_la_charge(&mut self) {
        let Some((de, quand)) = self.tas_pris else { return };
        if self.clock - quand > 2.0 {
            self.tas_pris = None;
        } else if let Some(k) = (0..pt::PASSANTS).find(|k| self.inv[*k].as_ref().and_then(pt::divise).is_some_and(|x| pt::pareil(&x.0, &de))) {
            self.tas_pris = None;
            self.select(k);
        }
    }
    pub(super) fn dessiner_les_tas(&self, out: &mut Ents, fonds: au_sol::Fonds, oeil: Vec3, voit: impl Fn(Vec3, f32) -> bool) {
        for (ou, (de, kg)) in &self.tas {
            let at = IVec3::from(self.loc_cell(*ou)).as_vec3() + Vec3::new(0.5, 0.0, 0.5);
            if at.distance_squared(oeil) > 72.0 * 72.0 || !voit(at + Vec3::Y * 0.4, 1.1) {
                continue;
            }
            let graine = (ou[0] as u32).wrapping_mul(73_856_093) ^ (ou[1] as u32).wrapping_mul(19_349_663) ^ (ou[2] as u32).wrapping_mul(83_492_791);
            let (l, loin) = (self.light_at(at + Vec3::Y * 0.5), at.distance_squared(oeil) > 20.0 * 20.0);
            // Ce que l'on porte entier se voit tel quel : des pommes, une pioche ; un gros tas montre celles du dessus.
            if let Some(n) = entieres(de, *kg as f64) {
                let (qui, tour) = ((de.id, de.art), (graine % 628) as f32 * 0.01);
                if n <= 24 && au_sol::dessiner(out, fonds, (de.id, de.art, n), at, tour, l, loin) >= n.min(if loin { 7 } else { 24 }) {
                    continue;
                }
                let [r, h] = pt::talus(de, *kg as f64).map(|v| v as f32);
                talus(out, at, [r * 0.94, h * 0.86], 0.0, peau(de), graine | 1, l);
                au_sol::etaler(out, fonds, qui, at, [r * 0.94, h * 0.86], graine, l, loin);
                continue;
            }
            dessiner(out, at, de, *kg as f64, graine, l, 1.0);
        }
    }
    /// Sous le viseur : ce qu'est ce tas, ce qu'il pese, et ce que l'on peut en faire.
    pub(super) fn dire_le_tas(&self, ui: &mut Ui, s: f32) {
        use shared::usa::dits::dit;
        if self.window != WindowKind::None || self.hide_hud {
            return;
        }
        let Some(v) = self.tas_vise else {
            // Ce que l'on tient par les brancards (un moment, quand cela change), ou la charrette que l'on regarde.
            let vue = self.a_bras_visee.and_then(|v| self.mobs.get(&v).map(|m| (v, m.kind)));
            let (v, k, geste) = match (self.brancards.zip(self.sa_charge()), vue) {
                (Some((v, (k, kg, _))), _) if self.clock - self.brancards_dit < 5.0 => (v, k, if kg > 0.0 { "Clic droit : verser · Accroupi : lâcher" } else { "Accroupi : lâcher" }),
                (None, Some((v, k))) => (v, k, if self.charge_tenue().is_some() { "Clic droit : y mettre ta charge" } else { "Clic droit : la prendre · Accroupi : l'ouvrir" }),
                _ => return,
            };
            let kg = self.chargements.get(&v).map_or(0.0, |c| c.1 as f64);
            let plein = shared::rangement::du_vehicule(k).map_or(0.0, |d| d.charge);
            let nom = mk::vehicle_item(k).map_or(String::new(), |i| kinchaku::label(&Stack::new(i, 1)));
            let dit = if kg < 0.05 { nom } else { redire(dit("{} : {} sur {}", &[&nom, &postes::cases::poids(kg), &postes::cases::poids(plein)])) };
            return self.sous_le_viseur(ui, s, dit, geste);
        };
        let (un, kg) = (shared::pesee::kilos(&v.de), postes::cases::poids(v.kg));
        let nom = kinchaku::label(&v.de);
        let entier = v.kg + 0.02 >= un;
        let l = if v.de.id == shared::apport::LOT || !pt::lourd(&v.de) {
            nom
        } else if entier {
            format!("{nom} · {kg}")
        } else {
            redire(dit("{} · {} sur {}", &[&nom, &kg, &postes::cases::poids(un)]))
        };
        let geste = if self.brancards.is_some() {
            "Clic gauche : charger"
        } else if pt::porte(&self.inv, &v.de) > 0.0 && !entier { "Clic droit : verser" } else if entier && pt::lourd(&v.de) && blocks::is_block_item(v.de.id) { "Clic gauche : en prendre · Clic droit : le redresser" } else { "Clic gauche : en prendre" };
        self.sous_le_viseur(ui, s, l, geste);
    }
    fn sous_le_viseur(&self, ui: &mut Ui, s: f32, l: String, geste: &str) {
        use shared::usa::dits::dit;
        let y = (ui.h / 2.0 + 18.0 * s).floor();
        for (k, (t, c)) in [(l, [1.0; 4]), (redire(dit(geste, &[])), [0.82, 0.86, 0.92, 0.9])].into_iter().enumerate() {
            let lw = Ui::text_width(&t, s);
            let y = y + k as f32 * 12.0 * s;
            ui.rect((ui.w - lw) / 2.0 - 4.0 * s, y - 2.0 * s, lw + 8.0 * s, 12.0 * s, [0.05, 0.05, 0.07, 0.55]);
            ui.text(((ui.w - lw) / 2.0).floor(), y, s, &t, c);
        }
    }
}
