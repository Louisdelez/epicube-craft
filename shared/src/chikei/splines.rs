//! G14 : les trois splines du relief de Minecraft (TerrainProvider : `overworldOffset`, `overworldFactor`,
//! `overworldJaggedness`), refaites en nos mots d'apres leurs points et leurs pentes. Une spline cubique de Hermite
//! (CubicSpline) lit l'une des grandeurs du climat ; chacun de ses points porte une valeur, ou une autre spline, et
//! une pente ; hors de ses bornes elle file droit selon la pente du bout.
use super::{peaks_valleys, Climate};
use std::sync::OnceLock;

#[derive(Clone, Copy)]
enum Coord {
    /// La continentalite.
    C,
    /// L'erosion.
    E,
    /// La bizarrerie brute (`ridges`).
    W,
    /// Pics et vallees (`ridges_folded`).
    Pv,
}

enum Spline {
    Const(f32),
    Multi { coord: Coord, locs: Vec<f32>, values: Vec<Spline>, ders: Vec<f32> },
}

impl Spline {
    fn at(&self, cl: &Climate) -> f32 {
        match self {
            Spline::Const(v) => *v,
            Spline::Multi { coord, locs, values, ders } => {
                let x = match coord {
                    Coord::C => cl.c,
                    Coord::E => cl.e,
                    Coord::W => cl.w,
                    Coord::Pv => cl.pv,
                };
                let n = locs.len();
                // Le premier point au-dela de x.
                let i = locs.iter().position(|l| *l > x).unwrap_or(n);
                if i == 0 {
                    return values[0].at(cl) + ders[0] * (x - locs[0]);
                }
                if i == n {
                    return values[n - 1].at(cl) + ders[n - 1] * (x - locs[n - 1]);
                }
                let (a, b) = (i - 1, i);
                let span = locs[b] - locs[a];
                let k = (x - locs[a]) / span;
                let (m, v) = (values[a].at(cl), values[b].at(cl));
                let o = ders[a] * span - (v - m);
                let p = -ders[b] * span + (v - m);
                lerp(k, m, v) + k * (1.0 - k) * lerp(k, o, p)
            }
        }
    }
}

fn lerp(k: f32, a: f32, b: f32) -> f32 {
    a + k * (b - a)
}

/// Un constructeur de spline : des points (lieu, valeur, pente).
struct B {
    coord: Coord,
    pts: Vec<(f32, Spline, f32)>,
}

fn on(coord: Coord) -> B {
    B { coord, pts: Vec::new() }
}

impl B {
    fn v(mut self, loc: f32, value: f32) -> B {
        self.pts.push((loc, Spline::Const(value), 0.0));
        self
    }
    fn vd(mut self, loc: f32, value: f32, der: f32) -> B {
        self.pts.push((loc, Spline::Const(value), der));
        self
    }
    fn s(mut self, loc: f32, value: Spline) -> B {
        self.pts.push((loc, value, 0.0));
        self
    }
    fn build(self) -> Spline {
        let mut locs = Vec::new();
        let mut values = Vec::new();
        let mut ders = Vec::new();
        for (l, v, d) in self.pts {
            locs.push(l);
            values.push(v);
            ders.push(d);
        }
        Spline::Multi { coord: self.coord, locs, values, ders }
    }
}

/// Une copie d'une spline (les splines se reprennent a plusieurs points).
fn dup(s: &Spline) -> Spline {
    match s {
        Spline::Const(v) => Spline::Const(*v),
        Spline::Multi { coord, locs, values, ders } => Spline::Multi { coord: *coord, locs: locs.clone(), values: values.iter().map(dup).collect(), ders: ders.clone() },
    }
}

fn slope(a: f32, b: f32, x0: f32, x1: f32) -> f32 {
    (b - a) / (x1 - x0)
}

/// La hauteur d'une crete de montagne selon la continentalite (mountainContinentalness).
fn mountain(c: f32, f: f32, h: f32) -> f32 {
    let k = 1.0 - (1.0 - f) * 0.5;
    let l = 0.5 * (1.0 - f);
    let n = (c + 1.17) * 0.460_829_47 * k - l;
    if c < h {
        n.max(-0.2222)
    } else {
        n.max(0.0)
    }
}

fn zero_point(f: f32) -> f32 {
    let i = 1.0 - (1.0 - f) * 0.5;
    let j = 0.5 * (1.0 - f);
    j / (0.460_829_47 * i) - 1.17
}

/// Les cretes des montagnes, lues sur pics et vallees (buildMountainRidgeSplineWithPoints).
fn mountain_ridge(f: f32, coast: bool) -> Spline {
    let mut b = on(Coord::Pv);
    let i = mountain(-1.0, f, -0.7);
    let k = mountain(1.0, f, -0.7);
    let l = zero_point(f);
    if -0.65 < l && l < 1.0 {
        let n = mountain(-0.65, f, -0.7);
        let p = mountain(-0.75, f, -0.7);
        let q = slope(i, p, -1.0, -0.75);
        b = b.vd(-1.0, i, q).v(-0.75, p).v(-0.65, n);
        let r = mountain(l, f, -0.7);
        let s = slope(r, k, l, 1.0);
        b = b.v(l - 0.01, r).vd(l, r, s).vd(1.0, k, s);
    } else {
        let n = slope(i, k, -1.0, 1.0);
        if coast {
            b = b.v(-1.0, i.max(0.2)).vd(0.0, lerp(0.5, i, k), n);
        } else {
            b = b.vd(-1.0, i, n);
        }
        b = b.vd(1.0, k, n);
    }
    b.build()
}

/// Une crete ordinaire, lue sur pics et vallees (ridgeSpline).
fn ridge(f: f32, g: f32, h: f32, i: f32, j: f32, k: f32) -> Spline {
    let l = (0.5 * (g - f)).max(k);
    let m = 5.0 * (h - g);
    on(Coord::Pv).vd(-1.0, f, l).vd(-0.4, g, l.min(m)).vd(0.0, h, m).vd(0.4, i, 2.0 * (i - h)).vd(1.0, j, 0.7 * (j - i)).build()
}

/// Le decalage selon l'erosion, pour une bande de continentalite (buildErosionOffsetSpline).
#[allow(clippy::too_many_arguments)]
fn erosion_offset(f: f32, g: f32, h: f32, i: f32, j: f32, k: f32, wet: bool, coast: bool) -> Spline {
    let s1 = mountain_ridge(lerp(i, 0.6, 1.5), coast);
    let s2 = mountain_ridge(lerp(i, 0.6, 1.0), coast);
    let s3 = mountain_ridge(i, coast);
    let s4 = ridge(f - 0.15, 0.5 * i, lerp(0.5, 0.5, 0.5) * i, 0.5 * i, 0.6 * i, 0.5);
    let s5 = ridge(f, j * i, g * i, 0.5 * i, 0.6 * i, 0.5);
    let s6 = ridge(f, j, j, g, h, 0.5);
    let s7 = ridge(f, j, j, g, h, 0.5);
    let s8 = on(Coord::Pv).v(-1.0, f).s(-0.4, dup(&s6)).v(0.0, h + 0.07).build();
    let s9 = ridge(-0.02, k, k, g, h, 0.0);
    let mut b = on(Coord::E).s(-0.85, s1).s(-0.7, s2).s(-0.4, s3).s(-0.35, s4).s(-0.1, s5).s(0.2, s6);
    if wet {
        b = b.s(0.4, dup(&s7)).s(0.45, dup(&s8)).s(0.55, s8).s(0.58, s7);
    }
    b.s(0.7, s9).build()
}

fn offset() -> Spline {
    let s1 = erosion_offset(-0.15, 0.0, 0.0, 0.1, 0.0, -0.03, false, false);
    let s2 = erosion_offset(-0.1, 0.03, 0.1, 0.1, 0.01, -0.03, false, false);
    let s3 = erosion_offset(-0.1, 0.03, 0.1, 0.7, 0.01, -0.03, true, true);
    let s4 = erosion_offset(-0.05, 0.03, 0.1, 1.0, 0.01, 0.01, true, true);
    on(Coord::C).v(-1.1, 0.044).v(-1.02, -0.2222).v(-0.51, -0.2222).v(-0.44, -0.12).v(-0.18, -0.12).s(-0.16, dup(&s1)).s(-0.15, s1).s(-0.1, s2).s(0.25, s3).s(1.0, s4).build()
}

/// La raideur selon l'erosion (getErosionFactor).
fn erosion_factor(f: f32, wet: bool) -> Spline {
    let base = || on(Coord::W).v(-0.2, 6.3).v(0.2, f).build();
    let mut b = on(Coord::E)
        .s(-0.6, base())
        .s(-0.5, on(Coord::W).v(-0.05, 6.3).v(0.05, 2.67).build())
        .s(-0.35, base())
        .s(-0.25, base())
        .s(-0.1, on(Coord::W).v(-0.05, 2.67).v(0.05, 6.3).build())
        .s(0.03, base());
    if wet {
        let s2 = || on(Coord::W).v(0.0, f).v(0.1, 0.625).build();
        let s3 = || on(Coord::Pv).v(-0.9, f).s(-0.69, s2()).build();
        b = b.v(0.35, f).s(0.45, s3()).s(0.55, s3()).v(0.62, f);
    } else {
        let s2 = || on(Coord::Pv).s(-0.7, base()).v(-0.15, 1.37).build();
        let s3 = || on(Coord::Pv).s(0.45, base()).v(0.7, 1.56).build();
        b = b.s(0.05, s3()).s(0.4, s3()).s(0.45, s2()).s(0.55, s2()).v(0.58, f);
    }
    b.build()
}

fn factor() -> Spline {
    on(Coord::C).v(-0.19, 3.95).s(-0.15, erosion_factor(6.25, true)).s(-0.1, erosion_factor(5.47, true)).s(0.03, erosion_factor(5.08, true)).s(0.06, erosion_factor(4.69, false)).build()
}

fn weird_jag(f: f32) -> Spline {
    on(Coord::W).v(-0.01, 0.63 * f).v(0.01, 0.3 * f).build()
}

fn ridge_jag(f: f32, g: f32) -> Spline {
    let h = peaks_valleys(0.4);
    let i = peaks_valleys(0.566_666_66);
    let j = (h + i) / 2.0;
    let mut b = on(Coord::Pv).v(h, 0.0);
    b = if g > 0.0 { b.s(j, weird_jag(g)) } else { b.v(j, 0.0) };
    b = if f > 0.0 { b.s(1.0, weird_jag(f)) } else { b.v(1.0, 0.0) };
    b.build()
}

fn erosion_jag(f: f32, g: f32, h: f32, i: f32) -> Spline {
    let s1 = ridge_jag(f, h);
    let s2 = ridge_jag(g, i);
    on(Coord::E).s(-1.0, s1).s(-0.78, dup(&s2)).s(-0.5775, s2).v(-0.375, 0.0).build()
}

fn jaggedness() -> Spline {
    on(Coord::C).v(-0.11, 0.0).s(0.03, erosion_jag(1.0, 0.5, 0.0, 0.0)).s(0.65, erosion_jag(1.0, 1.0, 1.0, 0.0)).build()
}

struct All {
    offset: Spline,
    factor: Spline,
    jag: Spline,
}

fn all() -> &'static All {
    static S: OnceLock<All> = OnceLock::new();
    S.get_or_init(|| All { offset: offset(), factor: factor(), jag: jaggedness() })
}

/// Le decalage (sans la constante −0,50375), le facteur et le dentele d'un climat.
pub fn shape(cl: &Climate) -> super::Shape {
    let s = all();
    super::Shape { offset: s.offset.at(cl), factor: s.factor.at(cl), jagged: s.jag.at(cl) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_splines_shape_like_minecraft() {
        let cl = |c: f32, e: f32, w: f32| Climate { c, e, w, pv: peaks_valleys(w), ..Default::default() };
        // Les fosses et les mers : les paliers de la spline.
        assert!((shape(&cl(-0.8, 0.0, 0.0)).offset + 0.2222).abs() < 1e-4);
        assert!((shape(&cl(-0.3, 0.0, 0.0)).offset + 0.12).abs() < 1e-4);
        assert!((shape(&cl(-0.3, 0.0, 0.0)).factor - 3.95).abs() < 1e-4);
        // Les terres : des plaines rabotees basses, des pics hauts et dentelés au coeur des terres.
        let plain = shape(&cl(0.3, 0.6, 0.1));
        let peak = shape(&cl(0.8, -0.9, 0.6667));
        assert!(plain.offset < 0.15, "{}", plain.offset);
        assert!(peak.offset > 0.6, "{}", peak.offset);
        assert!(peak.jagged >= 0.29 && plain.jagged == 0.0, "{} {}", peak.jagged, plain.jagged);
    }
}
