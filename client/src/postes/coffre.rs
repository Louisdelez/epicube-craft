//! Ce qui range : le coffre, le tonneau, la malle, le chariot, la tremie. On les voit en coupe, a leur vraie taille, et dedans chaque chose a
//! la sienne : ni case, ni pile, rien ne retrecit (`tas`). Ce qui est trop grand, trop lourd ou de trop n'entre pas, et on le voit. L'atelier
//! automatique, qui entasse sa matiere autour du modele, et le harnais des betes, avec leurs paniers.
use super::cases::{deposer, kilos, poids, porter, Besace, Cadre, Cases, Etalage, Place};
use super::meca::{acier, mat, uni, Mat, Meca};
use super::tas::{self, Charge, METRE};
use super::{conseiller, etiquette, Banc, Colonne, Lien};
use crate::bureau::Commun;
use crate::fenetres::{mot, nom_sorte, num, Dessin, Genre, Gui, Rect};
use crate::theme::*;
use glam::{Mat4, Vec3};
use shared::blocks::{self, B};
use shared::items::{self, Stack};
use shared::proto::{SlotRef, WindowKind};
use shared::rangement::{self as rg, Dedans, Reste};

pub const COFFRE: Dessin = [".........", ".#######.", "#########", "#########", "###...###", "###.#.###", "#########", "#########", "........."];
pub const FER: Dessin = ["..#####..", ".##...##.", "##.....##", "##.....##", "##.....##", "##.....##", "###...###", "###...###", "........."];
pub const ENGRENAGE: Dessin = ["...###...", ".#.###.#.", ".#######.", "####.####", "###...###", "####.####", ".#######.", ".#.###.#.", "...###..."];

/// Ce que c'est, a le voir.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Forme {
    Coffre,
    Tonneau,
    Laque(Option<u8>),
    Noir,
    Magasin,
    Tremie,
    Chariot,
    Brouette,
    Charrette,
    Disques,
}
fn forme(c: &Cases) -> Forme {
    match (c.kind, c.bloc) {
        (_, b) if b == shared::apport::BOITE_MUSIQUE => Forme::Disques,
        (_, b) if b == shared::shinbitsu::SHINBITSU => Forme::Noir,
        (_, b) if shared::jubako::is(b) => Forme::Laque(shared::jubako::color(b)),
        (_, b) if b == blocks::TARU => Forme::Tonneau,
        (WindowKind::Hopper, _) => Forme::Tremie,
        (WindowKind::Dispenser, _) => Forme::Magasin,
        _ if c.engin == shared::mobs::BROUETTE => Forme::Brouette,
        _ if c.engin == shared::mobs::CHARRETTE => Forme::Charrette,
        _ if c.mob != 0 => Forme::Chariot,
        _ => Forme::Coffre,
    }
}
/// Le creux de ce qui est ouvert, tel que le serveur l'a dit.
fn creux(c: &Cases, f: Forme) -> Dedans {
    c.creux.unwrap_or(match f {
        Forme::Tonneau => rg::TONNEAU,
        Forme::Tremie => rg::TREMIE,
        Forme::Magasin => rg::LANCEUR,
        Forme::Disques => rg::DISQUES,
        _ if c.kind == WindowKind::BigChest => rg::DOUBLE,
        _ => rg::COFFRE,
    })
}
/// A quelle hauteur est le fond.
fn fond(f: Forme) -> f32 {
    match f {
        Forme::Tremie => 7.0,
        Forme::Magasin => 10.2,
        Forme::Disques => 4.0,
        Forme::Chariot => 5.6,
        Forme::Brouette => 7.7,
        Forme::Charrette => 15.2,
        _ => 0.75,
    }
}
/// La moitie de sa largeur, sa hauteur, la moitie de sa profondeur, dans la scene.
fn mesures(d: &Dedans) -> Vec3 {
    Vec3::new(d.dims[0] as f32 / 2.0, d.dims[1] as f32, d.dims[2] as f32 / 2.0) * METRE
}
fn cadre(f: Forme, d: &Dedans) -> Cadre {
    let m = mesures(d);
    (Vec3::new(0.0, fond(f) + m.y * 0.36, m.z * 0.15), (m.y + m.z * 1.45 + fond(f) * 0.5 + 4.0).max(m.x * 1.45 + 4.0), 0.36, -0.82)
}
/// Quatre parois et un fond, ouverts par-dessus et coupes du cote ou l'on regarde : le milieu du fond, la moitie des cotes au-dedans, la
/// hauteur, l'epaisseur.
fn caisse(d: &mut Meca, o: Vec3, (x, z): (f32, f32), h: f32, e: f32, m: Mat, lacet: f32) {
    d.boite(o + Vec3::new(-x - e, -e, -z - e), o + Vec3::new(x + e, 0.0, z + e), m);
    let vers = Vec3::new(lacet.sin(), 0.0, lacet.cos());
    let haut = |n: Vec3| if n.dot(vers) > 0.30 { (h * 0.12).min(1.6) } else { h };
    for s in [-1.0, 1.0] {
        let a = if s < 0.0 { -z - e } else { z };
        d.boite(o + Vec3::new(-x - e, 0.0, a), o + Vec3::new(x + e, haut(Vec3::Z * s), a + e), m);
        let a = if s < 0.0 { -x - e } else { x };
        d.boite(o + Vec3::new(a, 0.0, -z), o + Vec3::new(a + e, haut(Vec3::X * s), z), m);
    }
}
/// D'ou l'on regarde, arrondi : le decor ne se refait que si l'on a tourne d'un cran.
fn cran(lacet: f32) -> (u64, f32) {
    let k = (lacet / 0.2618).round();
    ((k as i64).rem_euclid(24) as u64, k * 0.2618)
}
/// Une roue de bois et son cercle de fer.
fn roue_cerclee(d: &mut Meca, o: Vec3, r: f32, rais: usize) {
    d.volant(o, Vec3::Z, (r - 0.35, 1.1), 0.2, rais, mat("chene"));
    d.tour(o - Vec3::Z * 0.65, Vec3::Z, &[(r - 0.4, 0.0), (r, 0.0), (r, 1.3), (r - 0.4, 1.3), (r - 0.4, 0.0)], acier());
}
fn decor(d: &mut Meca, f: Forme, de: &Dedans, lacet: f32) {
    let (chene, fer) = (mat("chene"), acier());
    let (Vec3 { x, y: h, z }, y0) = (mesures(de), fond(f));
    let o = Vec3::Y * y0;
    let vers = Vec3::new(lacet.sin(), 0.0, lacet.cos());
    match f {
        Forme::Coffre | Forme::Laque(_) | Forme::Noir => {
            let (corps, garni) = match f {
                Forme::Laque(c) => {
                    let c = c.map_or(0x8a_2a_2a, |c| shared::dyes::RGB[c as usize & 15]);
                    let v = |k: u32| (c >> k & 255) as f32 / 255.0 * 0.8 + 0.04;
                    (uni(v(16), v(8), v(0)), uni(0.80, 0.63, 0.25))
                }
                Forme::Noir => (mat("obsidienne"), uni(0.20, 0.75, 0.66).luit(0.8)),
                _ => (chene, fer),
            };
            let e = 0.62;
            caisse(d, o, (x, z), h, e, corps, lacet);
            // Ses coins ferres du fond, ses poignees, et son couvercle leve contre le dos.
            for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let n = Vec3::new(sx, 0.0, sz);
                let haut = if n.dot(vers) > 0.30 { 1.7 } else { h };
                let a = o + Vec3::new(sx * (x + e * 0.5), 0.0, sz * (z + e * 0.5));
                d.boite(a - Vec3::new(0.42, e, 0.42), a + Vec3::new(0.42, haut, 0.42), garni);
            }
            for s in [-1.0, 1.0] {
                if s * vers.x < 0.30 {
                    d.tube(o + Vec3::new(s * (x + e + 0.5), h * 0.66, -2.2), o + Vec3::new(s * (x + e + 0.5), h * 0.66, 2.2), 0.24, garni);
                }
            }
            if vers.z > -0.30 {
                d.dans(Mat4::from_translation(o + Vec3::new(0.0, h + 0.1, -z - e)) * Mat4::from_rotation_x(-0.42), |d| {
                    d.boite([-x - e, 0.0, -0.8], [x + e, 1.75 * z, 0.0], corps);
                    for k in [-0.62, 0.62] {
                        d.boite([k * x - 0.5, 0.0, 0.0], [k * x + 0.5, 1.75 * z, 0.16], garni);
                    }
                });
            }
        }
        Forme::Tonneau => {
            // Ses douves, sauf celles qui cacheraient ce qu'il tient ; et ses cercles.
            let a = vers.z.atan2(vers.x) / std::f32::consts::TAU;
            let profil = |h: f32| {
                let b = |y: f32| 1.1 * (1.0 - (2.0 * y / 18.0 - 1.0).powi(2));
                let k = 7;
                let mut l: Vec<(f32, f32)> = (0..=k).map(|i| i as f32 / k as f32 * h).map(|y| (x + 0.7 + b(y), y)).collect();
                l.extend((0..=k).rev().map(|i| i as f32 / k as f32 * h).map(|y| (x + 0.05 + b(y), y)));
                l
            };
            d.tour([0.0, 0.0, 0.0], Vec3::Y, &[(0.0, 0.0), (x + 0.7, 0.0), (x + 0.7, y0), (0.0, y0)], chene);
            d.arc(o, Vec3::Y, &profil(h), (a + 0.20, a + 0.80), chene);
            d.arc(o, Vec3::Y, &profil(1.5), (a - 0.20, a + 0.20), chene);
            for y in [2.4, h - 3.4] {
                let r = x + 0.72 + 1.1 * (1.0 - (2.0 * (y + 0.5) / 18.0 - 1.0).powi(2));
                d.arc(o + Vec3::Y * y, Vec3::Y, &[(r, 0.0), (r + 0.18, 0.0), (r + 0.18, 1.0), (r, 1.0)], (a + 0.20, a + 0.80), fer);
            }
        }
        Forme::Tremie => {
            caisse(d, o, (x, z), h, 0.5, fer, lacet);
            // Quatre pans qui se resserrent sous la grille, et la goulotte.
            let anneau = |r: f32, y: f32| [Vec3::new(r, y, r), Vec3::new(-r, y, r), Vec3::new(-r, y, -r), Vec3::new(r, y, -r)];
            for (haut, bas) in [(anneau(x + 0.5, y0 - 0.5), anneau(2.6, 2.2)), (anneau(2.6, 2.2), anneau(2.6, 0.0))] {
                for k in 0..4 {
                    let j = (k + 1) % 4;
                    let n = (bas[j] - bas[k]).cross(haut[k] - bas[k]).normalize_or(Vec3::Y);
                    d.quad([bas[k], bas[j], haut[j], haut[k]], [-n; 4], [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]], fer);
                    d.quad([bas[j], bas[k], haut[k], haut[j]], [n; 4], [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]], fer);
                }
            }
        }
        Forme::Magasin => {
            caisse(d, o, (x, z), h, 0.5, fer, lacet);
            d.boite([-x - 0.4, 0.0, -z - 0.4], [x + 0.4, y0 - 0.5, z + 0.4], mat("pin"));
            for (i, k) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                d.boite([i * (x + 0.4) - 0.6, 0.0, k * (z + 0.4) - 0.6], [i * (x + 0.4) + 0.6, y0 - 0.5, k * (z + 0.4) + 0.6], fer);
            }
            // Sa bouche.
            d.tour([0.0, 5.0, z + 0.4], Vec3::Z, &[(1.9, 0.0), (2.9, 0.0), (3.3, 2.4), (2.4, 2.4), (1.9, 0.0)], fer);
            d.tour([0.0, 5.0, z + 0.5], Vec3::Z, &[(0.0, 0.0), (2.0, 0.0)], uni(0.03, 0.03, 0.04));
        }
        Forme::Disques => {
            d.boite([-x - 0.8, 0.0, -z - 0.8], [x + 5.5, y0 - 0.5, z + 0.8], chene);
            caisse(d, o, (x, z), h, 0.5, mat("pin"), lacet);
            d.tour([x + 3.0, y0 - 0.5, -1.0], Vec3::new(0.35, 1.0, -0.3), &[(0.7, 0.0), (0.7, 5.0), (1.7, 7.5), (4.6, 10.0), (4.4, 10.0), (1.5, 7.3), (0.5, 5.0)], mat("laiton"));
        }
        Forme::Brouette => {
            let (e, pin) = (0.4, mat("pin"));
            caisse(d, o, (x, z), h, e, pin, lacet);
            // Les longerons, des poignees a la roue ; les deux pieds ; la roue seule, devant, cerclee de fer.
            let roue = Vec3::new(x + 5.4, 4.2, 0.0);
            for s in [-1.0, 1.0] {
                d.tube([-x - 13.0, y0 + 0.9, s * z * 0.72], [roue.x, roue.y, s * 1.5], 0.55, chene);
                d.tube([-x * 0.62, y0 - 0.6, s * z * 0.72], [-x * 0.80, 0.0, s * z * 0.78], 0.5, chene);
                d.tube([-x - 13.0, y0 + 0.9, s * z * 0.72], [-x - 15.4, y0 + 1.1, s * z * 0.72], 0.44, mat("cuir"));
            }
            roue_cerclee(d, roue, 4.2, 6);
            d.tube(roue - Vec3::Z * 1.7, roue + Vec3::Z * 1.7, 0.3, fer);
        }
        Forme::Charrette => {
            let (e, pin) = (0.5, mat("pin"));
            caisse(d, o, (x, z), h, e, pin, lacet);
            // Ses montants, son essieu, ses deux grandes roues, ses brancards et leur barre.
            for (k, s) in [-0.97, -0.33, 0.33, 0.97].into_iter().flat_map(|k| [(k, -1.0), (k, 1.0)]) {
                let haut = if s * vers.z > 0.30 { (h * 0.12).min(1.6) } else { h + 0.5 };
                d.boite([k * x - 0.5, y0 - e, s * (z + e) - 0.35], [k * x + 0.5, y0 + haut, s * (z + e) + 0.35], chene);
            }
            for s in [-1.0, 1.0] {
                roue_cerclee(d, Vec3::new(0.0, 10.4, s * (z + e + 1.8)), 10.4, 10);
                d.tube([-x, y0 - 1.0, s * z * 0.78], [x + 22.0, y0 - 1.0, s * z * 0.78], 0.55, chene);
            }
            d.tube([0.0, 10.4, -z - e - 2.4], [0.0, 10.4, z + e + 2.4], 0.55, fer);
            d.boite([-1.0, 10.4, -z * 0.86], [1.0, y0 - e, z * 0.86], chene);
            d.tube([x + 22.0, y0 - 1.0, -z * 0.86], [x + 22.0, y0 - 1.0, z * 0.86], 0.5, chene);
        }
        Forme::Chariot => {
            let e = 0.6;
            caisse(d, o, (x, z), h, e, if x > 20.0 { chene } else { fer }, lacet);
            let r = if x > 20.0 { 5.0 } else { 3.2 };
            for q in [-0.68, 0.68] {
                for s in [-1.0, 1.0] {
                    d.volant([q * x, r, s * (z + e + 0.6)], Vec3::Z, (r, 0.7), 0.4, 5, fer);
                }
                d.tube([q * x, r, -z - e - 0.6], [q * x, r, z + e + 0.6], 0.4, fer);
            }
            for k in [-0.96, -0.32, 0.32, 0.96] {
                for s in [-1.0, 1.0] {
                    let haut = if s * vers.z > 0.30 { 1.2 } else { h };
                    d.boite([k * x - 0.4, y0 - e, s * (z + e) - 0.25], [k * x + 0.4, y0 + haut, s * (z + e) + 0.25], acier().teinte(0.8, 0.8, 0.8));
                }
            }
        }
    }
    // De quoi juger de sa taille : dix centimetres d'un trait a l'autre.
    if f != Forme::Tonneau && vers.z > 0.30 {
        tas::regle(d, o + Vec3::new(-x, (h * 0.12).min(1.6), z + 0.3), Vec3::X, Vec3::Z * 0.6, de.dims[0] as f32);
        tas::regle(d, o + Vec3::new(-x, 0.0, -z + 0.05), Vec3::Y, Vec3::X * 0.8, de.dims[1] as f32);
    }
}

/// Un sac ouvert devant soi : sa toile fendue, et ce qu'il tient. Rend la chose que l'on vise.
#[allow(clippy::too_many_arguments)]
pub fn sac_ouvert(g: &mut Gui, r: Rect, etal: &mut Etalage, sac: items::Id, l: Vec<Option<Stack>>, c: &mut Cases, b: &mut Commun, main: &mut super::cases::Portee) -> Option<u8> {
    let d = shared::kinchaku::dedans(sac);
    let m = mesures(&d);
    let ou: Cadre = (Vec3::new(0.0, m.y * 0.42, 0.0), (m.y + m.z * 1.2).max(m.x * 1.1) * 1.05, 0.4, -0.55);
    let (k, lacet) = cran(etal.lacet(&ou));
    etal.charge = Some(Charge { d, l, ou: Vec3::ZERO });
    (etal.muet, etal.un) = (true, true);
    let vu = etal.image(g, r, c, b, main, &[], ou, num("sac ouvert", sac as usize * 24 + k as usize), &|w, _, _| {
        // Une peau souple, arrondie, fendue du cote ou l'on regarde.
        let a = lacet.cos().atan2(lacet.sin()) / std::f32::consts::TAU;
        let r0 = m.x.max(m.z);
        let (rx, rz) = (m.x / r0, m.z / r0);
        let cuir = mat("cuir");
        w.dans(Mat4::from_scale(Vec3::new(rx, 1.0, rz)), |w| {
            let e = r0 * 0.05;
            let (ext, int) = (r0 * 1.42 + e, r0 * 1.42);
            let h = m.y;
            w.tour([0.0, -e, 0.0], Vec3::Y, &[(0.0, 0.0), (ext * 0.94, 0.0), (ext, e), (int, e), (0.0, e)], cuir);
            w.arc([0.0, 0.0, 0.0], Vec3::Y, &[(ext, 0.0), (ext * 1.05, h * 0.35), (ext, h * 0.75), (ext * 0.86, h), (int * 0.86, h), (int, h * 0.75), (int * 1.05, h * 0.35), (int, 0.0)], (a + 0.22, a + 0.78), cuir);
            w.arc([0.0, 0.0, 0.0], Vec3::Y, &[(ext, 0.0), (ext * 1.02, h * 0.14), (int * 1.02, h * 0.14), (int, 0.0)], (a - 0.22, a + 0.22), cuir);
            // Son lien.
            w.arc([0.0, h * 0.86, 0.0], Vec3::Y, &[(ext * 0.95, 0.0), (ext * 0.99, e * 0.7), (ext * 0.95, e * 1.4)], (a + 0.22, a + 0.78), uni(0.75, 0.62, 0.35));
        });
    }, Default::default(), false);
    vu.case
}

/// Son propre sac a dos, ouvert devant soi : ce qu'il tient, a sa vraie taille ; on y prend et l'on y pose. `l` : tout ce que l'on porte, la
/// ceinture masquee.
pub fn sac_a_dos(g: &mut Gui, r: Rect, etal: &mut Etalage, l: Vec<Option<Stack>>, c: &mut Cases, b: &mut Commun, main: &mut super::cases::Portee) -> Option<u8> {
    let d = rg::SAC_A_DOS;
    let m = mesures(&d);
    let ou: Cadre = (Vec3::new(0.0, m.y * 0.60, 0.0), m.y * 1.55 + 1.5, 0.34, -0.62);
    let (k, lacet) = cran(etal.lacet(&ou));
    etal.charge = Some(Charge { d, l, ou: Vec3::ZERO });
    (etal.sur_soi, etal.un) = (true, true);
    let vu = etal.image(g, r, c, b, main, &[], ou, num("sac a dos", k as usize), &|w, _, _| {
        // Une toile epaisse, arrondie aux coins, fendue du cote ou l'on regarde ; ses bretelles derriere, son rabat rejete.
        let (toile, cuir, laiton) = (mat("coton").teinte(0.42, 0.44, 0.30), mat("cuir"), uni(0.78, 0.62, 0.32));
        let vers = Vec3::new(lacet.sin(), 0.0, lacet.cos());
        let (e, h) = (0.32, m.y);
        w.boite([-m.x - e, -e, -m.z - e], [m.x + e, 0.0, m.z + e], cuir);
        // Les quatre pans, un peu bombes ; celui de devant est rabattu.
        let n = 7;
        for (nn, demi, prof) in [(Vec3::Z, m.x, m.z), (-Vec3::Z, m.x, m.z), (Vec3::X, m.z, m.x), (-Vec3::X, m.z, m.x)] {
            let haut = if nn.dot(vers) > 0.30 { h * 0.14 } else { h };
            let t = Vec3::Y.cross(nn);
            let p = |i: usize, j: usize, ep: f32| {
                let (u, v) = (i as f32 / n as f32 * 2.0 - 1.0, j as f32 / n as f32);
                let bombe = 0.9 * (1.0 - u * u) * (std::f32::consts::PI * (v * haut / h).clamp(0.05, 0.95)).sin();
                nn * (prof + ep + bombe) + t * (u * (demi + ep)) + Vec3::Y * v * haut
            };
            for (i, j) in (0..n).flat_map(|i| (0..n).map(move |j| (i, j))) {
                for (ep, s) in [(e, 1.0), (0.02, -1.0)] {
                    let q = if s > 0.0 { [p(i, j, ep), p(i + 1, j, ep), p(i + 1, j + 1, ep), p(i, j + 1, ep)] } else { [p(i + 1, j, ep), p(i, j, ep), p(i, j + 1, ep), p(i + 1, j + 1, ep)] };
                    w.quad(q, [nn * s; 4], [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]], toile);
                }
            }
            // L'ourlet de cuir.
            for i in 0..n {
                w.tube(p(i, n, e * 0.5), p(i + 1, n, e * 0.5), 0.26, cuir);
            }
        }
        if vers.z > -0.30 {
            // Le dos : le rabat pend derriere, et les deux bretelles.
            w.dans(Mat4::from_translation(Vec3::new(0.0, h, -m.z - e - 0.9)) * Mat4::from_rotation_x(-0.35), |w| {
                w.boite([-m.x, 0.0, -0.3], [m.x, m.z * 1.7, 0.0], toile);
                for x in [-0.5, 0.5] {
                    w.boite([x * m.x - 0.35, 0.0, 0.0], [x * m.x + 0.35, m.z * 1.9, 0.12], cuir);
                    w.boite([x * m.x - 0.55, m.z * 1.55, 0.05], [x * m.x + 0.55, m.z * 1.55 + 0.8, 0.22], laiton);
                }
            });
        }
        if vers.z > 0.30 {
            tas::regle(w, Vec3::new(-m.x, h * 0.14, m.z + 1.4), Vec3::X, Vec3::Z * 0.5, d.dims[0] as f32);
        }
    }, Default::default(), false);
    vu.case
}

/// La place prise et la charge portee : deux jauges.
pub fn jauge(g: &mut Gui, r: Rect, nom: &str, dit: &str, part: f64) {
    let lt = g.large(dit);
    g.dans([r[0], r[1], r[2] - lt - g.p(4.0), g.p(10.0)], &mot(nom), DOUX, false);
    g.txt(r[0] + r[2] - lt, r[1] + g.k, dit, if part > 0.97 { ORANGE } else { TEXTE });
    let q = [r[0], r[1] + g.p(11.0), r[2], g.p(3.0)];
    g.rond(q, 1.5, CREUX);
    g.rond([q[0], q[1], q[2] * part.clamp(0.0, 1.0) as f32, q[3]], 1.5, if part > 0.97 { ORANGE } else { BLEU });
}
fn jauges(g: &mut Gui, o: &mut Colonne, d: &Dedans, l: &[Option<Stack>]) {
    let (kg, v) = (rg::kilos(l), rg::litres(l));
    for (nom, dit, part) in [
        ("Charge", format!("{} / {}", poids(kg).replace('—', "0"), poids(d.charge)), kg / d.charge),
        ("Place", format!("{v:.0} / {:.0} L", d.litres()), v / d.litres()),
    ] {
        o.dire(g, nom, &dit, if part > 0.97 { ORANGE } else { TEXTE });
        let q = [o.x, o.y - g.p(1.0), o.w, g.p(3.0)];
        g.rond(q, 1.5, CREUX);
        g.rond([q[0], q[1], q[2] * part.clamp(0.0, 1.0) as f32, q[3]], 1.5, if part > 0.97 { ORANGE } else { BLEU });
        o.y += g.p(7.0);
    }
}
/// Ce que la main vient de lacher au-dessus d'un chargement : elle entre, ou l'on dit pourquoi non.
fn charger(g: &Gui, d: &super::cases::Depot, n: u8, vue: Rect, r: Rect, vu: &super::cases::Vu, etal: &mut Etalage, dit: &mut Option<(String, f32)>, b: &mut Commun) {
    let du_sac = matches!(d.de, SlotRef::Inv(_));
    let ici = crate::fenetres::dedans(g.inp.mouse, vue);
    if let (true, true, Some(ch)) = (du_sac, d.clic || ici, &etal.charge) {
        // Un sac range la-dedans prend ce qu'on lui donne.
        if let Some(k) = vu.case.filter(|k| !d.clic && ch.l.get(*k as usize).is_some_and(|s| s.is_some_and(|s| shared::kinchaku::is(s.id)))) {
            return porter(b, d.de, Some(SlotRef::Cont(k)), n);
        }
        if let Err(x) = etal.tas.essayer(ch, &d.st) {
            *dit = Some((tas::dire_le_refus(x, &d.st, &ch.d), g.t + 3.5));
            return;
        }
    }
    deposer(g, d, n, vue, r, None, b);
}
/// Ce que l'on vient de lui refuser se lit un moment.
fn refuse(g: &mut Gui, vue: Rect, dit: &mut Option<(String, f32)>) -> bool {
    if dit.as_ref().is_some_and(|x| x.1 < g.t) {
        *dit = None;
    }
    if let Some((t, _)) = dit {
        conseiller(g, vue, t, ORANGE);
    }
    dit.is_some()
}

// ---- Ranger ----

pub struct Rangement {
    etal: Etalage,
    besace: Besace,
    cherche: String,
    dit: Option<(String, f32)>,
    bloc: B,
    engin: shared::mobs::Espece,
    nom: &'static str,
}
impl Default for Rangement {
    fn default() -> Self {
        Rangement { etal: Etalage::default(), besace: Besace::a_l_unite(), cherche: String::new(), dit: None, bloc: 0, engin: 0, nom: "Coffre" }
    }
}
/// Ce qui se ressemble se dit d'une ligne : la premiere case qui en a, une unite, combien, les kilos ; du plus lourd au plus leger.
pub fn inventaire(l: &[Option<Stack>]) -> Vec<(u8, Stack, u32, f64)> {
    let mut r: Vec<(u8, Stack, u32, f64)> = Vec::new();
    for (k, st) in l.iter().enumerate().filter_map(|(k, s)| Some((k, (*s)?))) {
        match r.iter_mut().find(|x| items::same(&x.1, &st)) {
            Some(x) => (x.2, x.3) = (x.2 + st.n as u32, x.3 + kilos(&st)),
            None => r.push((k as u8, Stack { n: 1, ..st }, st.n as u32, kilos(&st))),
        }
    }
    r.sort_by(|a, b| b.3.total_cmp(&a.3));
    r
}
/// Une chose d'une liste : son image, combien, son nom, ses kilos.
pub fn ligne(g: &mut Gui, q: Rect, st: &Stack, n: u32, kg: f64) {
    let e = g.p(12.0);
    g.ui.item(q[0] + g.p(1.0), q[1] + g.p(1.0), e, st);
    let t = poids(kg);
    let lt = g.large(&t);
    let nom = if n > 1 { format!("{n} × {}", crate::kinchaku::label(st)) } else { crate::kinchaku::label(st) };
    g.dans([q[0] + e + g.p(4.0), q[1], q[2] - e - lt - g.p(9.0), q[3]], &nom, TEXTE, false);
    g.dans([q[0] + q[2] - lt - g.p(2.0), q[1], lt + g.k, q[3]], &t, DOUX, false);
}
impl Banc for Rangement {
    fn nom(&self) -> String {
        if let Some(i) = shared::mobs::vehicle_item(self.engin) {
            return items::name(i);
        }
        if self.bloc == 0 { mot(self.nom) } else { items::name(self.bloc as items::Id) }
    }
    fn icone(&self) -> &'static Dessin {
        &COFFRE
    }
    fn image(&mut self, g: &mut Gui, r: Rect, b: &mut Commun, _: &mut Lien) {
        let Some(mut c) = b.cases.take() else { return };
        (self.bloc, self.engin) = (c.bloc, c.engin);
        self.nom = if c.mob != 0 { "Chariot" } else { "Coffre" };
        let hs = g.p(Besace::HAUT);
        let (mut o, vue) = Colonne::a_droite(g, [r[0], r[1], r[2], r[3] - hs]);
        let f = forme(&c);
        let d = creux(&c, f);
        let vide = c.cont.iter().all(|s| s.is_none());
        g.debut(vue);
        let ou = cadre(f, &d);
        let (k, lacet) = cran(self.etal.lacet(&ou));
        self.etal.charge = Some(Charge { d, l: c.cont.clone(), ou: Vec3::Y * fond(f) });
        self.etal.un = self.besace.part == shared::postes::Part::Un;
        let cle = num(&format!("{f:?}{:?}", d.dims), k as usize);
        let vu = self.etal.image(g, vue, &mut c, b, &mut self.besace.main, &[], ou, cle, &|m, _, _| decor(m, f, &d, lacet), Default::default(), false);
        if !refuse(g, vue, &mut self.dit) && vide && self.besace.main.libre() {
            conseiller(g, vue, &mot("Il est vide : glisses-y ce que tu portes."), DOUX);
        }
        g.fin();

        jauges(g, &mut o, &d, &c.cont);
        if self.etal.tas.dehors > 0 {
            o.dire(g, "Déborde", &self.etal.tas.dehors.to_string(), ORANGE);
        }
        o.y += g.p(2.0);
        g.champ(num("chercher", 0), [o.x, o.y, o.w, g.p(14.0)], &mut self.cherche, &mot("Chercher"), 40);
        o.y += g.p(20.0);
        let cle = shared::commands::plain(&self.cherche).to_lowercase();
        let va = |st: &Stack| cle.is_empty() || shared::commands::plain(&crate::kinchaku::label(st)).to_lowercase().contains(&cle);
        let l: Vec<_> = inventaire(&c.cont).into_iter().filter(|x| va(&x.1)).collect();
        let zone = [o.x, o.y, o.w, (o.bas - g.p(62.0) - o.y).max(0.0)];
        g.debut(zone);
        let h = g.p(15.0);
        let defile = g.defiler(num("liste", 0), zone, l.len() as f32 * h);
        for (k, (case, st, n, kg)) in l.iter().enumerate() {
            let q = [zone[0], zone[1] + k as f32 * h - defile, zone[2] - g.p(5.0), h - g.p(1.0)];
            if q[1] + q[3] < zone[1] || q[1] > zone[1] + zone[3] {
                continue;
            }
            let sur = g.sur(q);
            if sur {
                g.rond(q, 3.0, SURVOL);
            }
            ligne(g, q, st, *n, *kg);
            super::cases::toucher(g, sur, q, SlotRef::Cont(*case), st, &mut c, b, &mut self.besace.main);
        }
        g.fin();
        if o.pied(g, "Tout prendre", if vide { Genre::Eteint } else { Genre::Simple }) {
            for k in (0..c.cont.len()).filter(|k| c.cont[*k].is_some() && !c.verrou(SlotRef::Cont(*k as u8))) {
                porter(b, SlotRef::Cont(k as u8), None, 255);
            }
        }
        let range = |b: &mut Commun, seulement: &dyn Fn(&Stack) -> bool| {
            // La ceinture reste a la taille.
            for (k, st) in b.inv.clone().iter().enumerate().skip(9).filter_map(|(k, s)| Some((k, (*s)?))) {
                if seulement(&st) && !c.verrou(SlotRef::Inv(k as u8)) {
                    porter(b, SlotRef::Inv(k as u8), None, 255);
                }
            }
        };
        if o.pied(g, "Tout ranger", Genre::Simple) {
            range(b, &|_| true);
        }
        if o.pied(g, "Ranger ce qu'il a déjà", if vide { Genre::Eteint } else { Genre::Fort }) {
            let ici: std::collections::HashSet<_> = c.cont.iter().flatten().map(|s| s.id).collect();
            range(b, &|s| ici.contains(&s.id));
        }

        self.besace.reste = Some(Reste::de(d, &c.cont));
        self.besace.image(g, [r[0], r[1] + r[3] - hs, r[2], hs], &mut c, b, &|_| true, "Tu ne portes rien.");
        if let Some(d) = self.besace.main.suivre(g) {
            let n = self.besace.combien(g, &d);
            charger(g, &d, n, vue, r, &vu, &mut self.etal, &mut self.dit, b);
        }
        b.cases = Some(c);
    }
}

// ---- L'atelier automatique ----

pub struct Automate {
    etal: Etalage,
    besace: Besace,
    dit: Option<(String, f32)>,
}
impl Default for Automate {
    fn default() -> Self {
        Automate { etal: Etalage::default(), besace: Besace::a_l_unite(), dit: None }
    }
}
/// La place du modele, que tient son bras.
const MODELE: usize = 4;
/// Le chargement seul : ce qui n'en est pas est masque.
fn sans(l: &[Option<Stack>], hors: &[usize]) -> Vec<Option<Stack>> {
    l.iter().enumerate().map(|(k, s)| if hors.contains(&k) { Some(Stack::new(items::LOCKED_SLOT, 1)) } else { *s }).collect()
}
impl Banc for Automate {
    fn nom(&self) -> String {
        items::name(blocks::ARTISAN as items::Id)
    }
    fn icone(&self) -> &'static Dessin {
        &ENGRENAGE
    }
    fn image(&mut self, g: &mut Gui, r: Rect, b: &mut Commun, _: &mut Lien) {
        use shared::ateliers as at;
        let Some(mut c) = b.cases.take() else { return };
        c.cont.resize(c.cont.len().max(9), None);
        let hs = g.p(Besace::HAUT);
        let (mut o, vue) = Colonne::a_droite(g, [r[0], r[1], r[2], r[3] - hs]);
        let d = c.creux.unwrap_or(rg::BATI);
        let (m, fond) = (mesures(&d), 2.0);
        // Son bras presente le modele au bout de la table.
        let bras = Vec3::new(m.x + 9.0, 7.4, 0.0);
        let modele = c.cont[MODELE].filter(|s| s.id != items::LOCKED_SLOT);
        let places = [Place { nom: "Le modèle", ..Place::neuve(SlotRef::Cont(MODELE as u8), modele, bras, 7.0) }];
        let schema = modele.and_then(|s| shared::modeles::de(s.id));
        let mut vif = Meca::default();
        for (x, s, n) in [(-m.x - 2.4, 1.0, 4.2f32), (-m.x - 2.4, -1.0, 3.0)] {
            // Ses roues tournent quand il a de quoi faire.
            vif.volant([x, 6.0 + 3.4 * s, 2.5 * s], Vec3::X, (n, 0.9), if schema.is_some() { g.t * 0.8 * s * 4.2 / n } else { 0.3 }, 6, mat("laiton"));
        }
        g.debut(vue);
        let ou: Cadre = (Vec3::new(3.0, 6.5, 0.0), 35.0, 0.36, -0.78);
        let (k, lacet) = cran(self.etal.lacet(&ou));
        let tas = Charge { d, l: sans(&c.cont, &[MODELE]), ou: Vec3::Y * fond };
        self.besace.reste = Some(Reste::de(d, &tas.l));
        (self.etal.charge, self.etal.un) = (Some(tas), self.besace.part == shared::postes::Part::Un);
        let vu = self.etal.image(g, vue, &mut c, b, &mut self.besace.main, &places, ou, k, &|w, _, _| {
            let (chene, fer) = (mat("chene"), acier());
            caisse(w, Vec3::Y * fond, (m.x, m.z), m.y * 0.55, 0.6, chene, lacet);
            for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let haut = if x * lacet.sin() + z * lacet.cos() > 0.30 { 3.4 } else { m.y + fond };
                w.boite([x * (m.x + 0.6) - 0.6, 0.0, z * (m.z + 0.6) - 0.6], [x * (m.x + 0.6) + 0.6, haut, z * (m.z + 0.6) + 0.6], fer);
            }
            // La table du modele, son pied tourne, et la bouche par ou sort ce qu'il fait.
            w.boite([m.x + 1.2, 1.2, -3.4], [m.x + 13.0, 2.0, 3.4], fer);
            w.tour([bras.x, 2.0, bras.z], Vec3::Y, &[(3.0, 0.0), (1.4, 1.0), (1.4, 3.8), (3.8, 5.0), (3.8, 5.4), (0.0, 5.4)], mat("laiton"));
            w.tour([m.x + 0.9, 4.4, 0.0], Vec3::X, &[(0.0, 0.05), (2.0, 0.05)], uni(0.03, 0.03, 0.04));
        }, (vif, Meca::default()), false);
        if !refuse(g, vue, &mut self.dit) {
            if modele.is_none() {
                conseiller(g, vue, &mot("Pose sur le pied ce qu'il doit refaire."), TEXTE);
            } else if schema.is_none() {
                conseiller(g, vue, &mot("Il n'a pas de schéma de cette chose."), ORANGE);
            }
        }
        g.fin();

        jauges(g, &mut o, &d, &sans(&c.cont, &[MODELE]));
        o.y += g.p(4.0);
        if let Some(m) = schema {
            let st = Stack::new(m.id, m.n);
            let e = g.p(24.0);
            g.ui.item(o.x, o.y, e, &st);
            g.dans([o.x + e + g.p(5.0), o.y, o.w - e - g.p(5.0), e], &crate::kinchaku::label(&st), TEXTE, false);
            o.y += e + g.p(6.0);
            // Ce qu'il lui faut, et ce qu'il en a.
            let bacs: Vec<Option<Stack>> = c.cont.iter().enumerate().map(|(k, s)| s.filter(|s| k != MODELE && s.id != items::LOCKED_SLOT)).collect();
            let mut pret = true;
            for (s, kg) in &m.cout {
                let la = shared::sortes::dans_le_sac(&bacs, *s);
                pret &= la >= kg * 0.999;
                o.nommer(g, &nom_sorte(*s), &format!("{} / {}", poids(la).replace('—', "0"), poids(*kg)), if la >= kg * 0.999 { VERT } else { ORANGE });
                if o.y > o.bas - g.p(40.0) {
                    break;
                }
            }
            o.y += g.p(4.0);
            let mach = &at::MACHINES[m.machine as usize];
            let (t, col) = if mach.bloc == blocks::KAJIBA { ("Il lui faut un feu de forge à côté.", JAUNE) } else if pret { ("Il attend une impulsion pour le faire.", VERT) } else { ("Donne-lui de quoi le faire.", DOUX) };
            for l in crate::atelier::couper(&mot(t), o.w, g.k) {
                g.txt(o.x, o.y, &l, col);
                o.y += g.p(10.0);
            }
        }
        self.besace.image(g, [r[0], r[1] + r[3] - hs, r[2], hs], &mut c, b, &|_| true, "Tu ne portes rien.");
        if let Some(d) = self.besace.main.suivre(g) {
            let n = self.besace.combien(g, &d);
            match vu.place {
                Some(_) => deposer(g, &d, 1, vue, r, Some(&places[0]), b),
                None => charger(g, &d, n, vue, r, &vu, &mut self.etal, &mut self.dit, b),
            }
        }
        b.cases = Some(c);
    }
}

// ---- Le harnais ----

pub struct Harnais {
    etal: Etalage,
    besace: Besace,
    dit: Option<(String, f32)>,
}
impl Default for Harnais {
    fn default() -> Self {
        Harnais { etal: Etalage::default(), besace: Besace::a_l_unite(), dit: None }
    }
}
/// Ce que veut chaque place d'une bete, si elle l'a.
fn harnais(kind: WindowKind) -> &'static [(u8, &'static str)] {
    match kind {
        WindowKind::Mount => &[(0, "La selle"), (1, "L'armure")],
        WindowKind::Llama => &[(1, "Le tapis")],
        _ => &[(0, "La selle")],
    }
}
impl Banc for Harnais {
    fn nom(&self) -> String {
        mot("Harnais")
    }
    fn icone(&self) -> &'static Dessin {
        &FER
    }
    fn image(&mut self, g: &mut Gui, r: Rect, b: &mut Commun, _: &mut Lien) {
        let Some(mut c) = b.cases.take() else { return };
        let bete = c.bete.take();
        let hs = g.p(Besace::HAUT);
        let (mut o, vue) = Colonne::a_droite(g, [r[0], r[1], r[2], r[3] - hs]);
        let l = harnais(c.kind);
        // La bete fait face a gauche ; ses paniers sont poses devant elle, a leur vraie taille.
        let bat = c.creux.filter(|_| c.cont.len() > 2);
        let ou = |d: &Dedans| Vec3::new(0.0, 1.0, 15.0 + d.dims[2] as f32 * METRE / 2.0);
        let mut places: Vec<Place> = Vec::new();
        for (k, nom) in l {
            let ou = if *k == 0 { Vec3::new(0.0, 27.0, 0.0) } else { Vec3::new(0.0, 17.0, 10.0) };
            places.push(Place { nom, ..Place::neuve(SlotRef::Cont(*k), None, ou, 7.0) });
        }
        let mut vif = Meca::default();
        let mut haut = 30.0;
        if let Some(x) = &bete {
            if let Some(m) = b.vitrine.bete(x.modele) {
                let taille = m.parts.iter().map(|p| p.c.y + p.h.y).fold(0.5, f32::max);
                haut = (taille * 20.0).max(18.0);
                let souffle = (g.t * 1.4).sin() * 0.05;
                vif.dans(Mat4::from_rotation_y(-std::f32::consts::FRAC_PI_2) * Mat4::from_scale(Vec3::splat(20.0)), |d| {
                    d.corps(&m, souffle);
                    for (p, h, rgb) in &x.parures {
                        let c = rgb.map(|v| v as f32 / 255.0);
                        d.pave(Vec3::from(*p), glam::Quat::IDENTITY, Vec3::from(*h), None, uni(c[0], c[1], c[2]));
                    }
                });
            }
        }
        for p in places.iter_mut().take(l.len()) {
            p.ou.y = if p.de == Some(SlotRef::Cont(0)) { haut * 0.66 } else { haut * 0.50 };
        }
        let cadre: Cadre = (Vec3::new(0.0, haut * 0.47, if bat.is_some() { 7.0 } else { 0.0 }), haut * 1.7 + 14.0, 0.42, -0.30);
        let (cran, lacet) = cran(self.etal.lacet(&cadre));
        self.etal.charge = bat.map(|d| Charge { d, l: sans(&c.cont, &[0, 1]), ou: ou(&d) });
        self.etal.un = self.besace.part == shared::postes::Part::Un;
        g.debut(vue);
        let vu = self.etal.image(g, vue, &mut c, b, &mut self.besace.main, &places, cadre, if bat.is_some() { cran + 1 } else { 0 }, &|w, _, _| {
            if let Some(d) = &bat {
                let m = mesures(d);
                caisse(w, ou(d), (m.x, m.z), m.y, 0.5, mat("chene"), lacet);
                // Deux paniers, qu'un bat tient ensemble.
                w.boite(ou(d) + Vec3::new(-m.x, 0.0, -0.2), ou(d) + Vec3::new(m.x, m.y * 0.12, 0.2), mat("chene"));
            }
        }, (vif, Meca::default()), false);
        // Ce qu'elle porte se dit la ou c'est, et se reprend d'un clic.
        let libre = self.besace.main.libre();
        for (k, (case, nom)) in l.iter().enumerate() {
            let st = c.cont.get(*case as usize).copied().flatten();
            if let Some(p) = crate::scene::a_l_ecran(&vu.vp, vue, places[k].ou) {
                let t = st.map_or_else(|| mot(nom), |s| crate::kinchaku::label(&s));
                let q = etiquette(g, vue, (p.0, p.1 - g.p(18.0)), &t, false);
                if let (Some(st), true) = (st, libre) {
                    let sur = g.sur(q);
                    super::cases::toucher(g, sur, q, SlotRef::Cont(*case), &st, &mut c, b, &mut self.besace.main);
                }
            }
        }
        g.fin();

        if let Some(x) = &bete {
            g.ui.gras(o.x, o.y, g.k * 1.3, &x.nom, TEXTE);
            o.y += g.p(18.0);
        }
        for (case, nom) in l {
            let st = c.cont.get(*case as usize).copied().flatten();
            let q = [o.x, o.y, o.w, g.p(24.0)];
            g.rond(q, 5.0, PANNEAU);
            let e = g.p(18.0);
            match st {
                Some(st) => {
                    g.ui.item(q[0] + g.p(3.0), q[1] + g.p(3.0), e, &st);
                    g.dans([q[0] + e + g.p(8.0), q[1], q[2] - e - g.p(10.0), q[3]], &crate::kinchaku::label(&st), TEXTE, false);
                    let sur = g.sur(q);
                    super::cases::toucher(g, sur, q, SlotRef::Cont(*case), &st, &mut c, b, &mut self.besace.main);
                }
                None => g.dans([q[0] + g.p(8.0), q[1], q[2] - g.p(12.0), q[3]], &format!("{} : {}", mot(nom), mot("rien")), PALE, false),
            }
            o.y += g.p(28.0);
        }
        if let (Some(d), Some(ch)) = (&bat, &self.etal.charge) {
            jauges(g, &mut o, d, &ch.l);
        }
        refuse(g, vue, &mut self.dit);
        self.besace.reste = None;
        self.besace.image(g, [r[0], r[1] + r[3] - hs, r[2], hs], &mut c, b, &|_| true, "Tu ne portes rien.");
        if let Some(d) = self.besace.main.suivre(g) {
            let n = self.besace.combien(g, &d);
            match vu.place {
                Some(k) => deposer(g, &d, 1, vue, r, Some(&places[k]), b),
                None if bat.is_some() => charger(g, &d, n, vue, r, &vu, &mut self.etal, &mut self.dit, b),
                None => deposer(g, &d, n, vue, r, None, b),
            }
        }
        c.bete = bete;
        b.cases = Some(c);
    }
}

/// La brouette et la charrette, a demi pleines.
#[cfg(test)]
pub fn essais_a_bras() -> Vec<Cases> {
    use shared::{mobs as mk, portage as pt};
    let tas = |b: B, kg: f64| pt::morceau(&Stack::new(b as items::Id, 1), kg);
    [(mk::BROUETTE, vec![tas(blocks::DIRT, 70.0), Some(Stack::new(items::tool_id(items::SHOVEL, 2), 1))]), (mk::CHARRETTE, vec![tas(blocks::STONE, 300.0), tas(blocks::LOG, 90.0), Some(Stack::new(items::BUCKET, 2))])]
        .into_iter()
        .map(|(k, l)| {
            let mut c = Cases::neuves(WindowKind::Chest, 0, 7);
            (c.engin, c.creux, c.cont) = (k, rg::du_vehicule(k), l);
            c.cont.resize(mk::cargo_slots(k), None);
            c
        })
        .collect()
}
#[cfg(test)]
pub fn essais() -> Vec<Cases> {
    // De quoi remplir un creux, autant qu'il y en tient vraiment.
    let garnir = |d: &Dedans, n: usize| {
        let l = [
            (items::tool_id(items::PICK, 2), 1), (items::tool_id(items::SWORD, 2), 2), (items::APPLE, 30), (items::IRON_INGOT, 12), (items::BREAD, 6), (items::YUMI, 1), (items::ARROW, 24), (items::COAL, 1),
            (items::ARMOR_BASE, 1), (items::BUCKET, 2), (items::STICK, 18), (items::DIAMOND, 7), (items::BOOK, 9), (items::XP_BOTTLE, 5), (items::LEATHER, 4),
        ];
        let mut l: Vec<_> = l.iter().map(|(id, n)| Some(Stack::new(*id, *n))).collect();
        l.resize(n.max(l.len()), None);
        rg::cale(d, l)
    };
    let mut l = vec![];
    for (kind, bloc, mob, n) in [
        (WindowKind::Chest, blocks::CHEST, 0, 27), (WindowKind::BigChest, blocks::CHEST, 0, 54), (WindowKind::Chest, blocks::TARU, 0, 27), (WindowKind::Chest, shared::jubako::block(Some(11)), 0, 27),
        (WindowKind::Chest, shared::shinbitsu::SHINBITSU, 0, 27), (WindowKind::Hopper, blocks::HOPPER, 0, 5), (WindowKind::Dispenser, blocks::DISPENSER, 0, 9), (WindowKind::Dispenser, shared::apport::BOITE_MUSIQUE, 0, 9),
        (WindowKind::Chest, 0, 7, 27), (WindowKind::Crafter, blocks::ARTISAN, 0, 9), (WindowKind::Mount, 0, 7, 2), (WindowKind::Pack, 0, 7, 17), (WindowKind::Llama, 0, 7, 11), (WindowKind::Camel, 0, 7, 2),
    ] {
        let mut c = Cases::neuves(kind, bloc, mob);
        let d = match kind {
            WindowKind::Pack => rg::de_la_bete(shared::mobs::ROBA, 1, true, false),
            WindowKind::Llama => rg::de_la_bete(shared::mobs::KAMOSHIKA, 3, true, false),
            WindowKind::Mount | WindowKind::Camel => None,
            WindowKind::Crafter => Some(rg::BATI),
            _ if mob != 0 => Some(rg::CHARIOT),
            _ => rg::du_bloc(bloc, kind == WindowKind::BigChest),
        };
        c.creux = d;
        c.cont = d.map_or(vec![None; n], |d| garnir(&d, n));
        if bloc == shared::apport::BOITE_MUSIQUE {
            c.cont = (0..9).map(|k| Some(Stack::new(shared::chikuonki::FIRST + k, 1))).collect();
        }
        match kind {
            WindowKind::Crafter => {
                c.cont[MODELE] = Some(Stack::new(items::tool_id(items::PICK, 2), 1));
            }
            WindowKind::Mount | WindowKind::Pack | WindowKind::Llama | WindowKind::Camel => {
                use shared::mobs as mk;
                if d.is_some() {
                    c.cont.splice(0..0, [None, None]);
                }
                c.cont[0] = (kind != WindowKind::Llama).then(|| Stack::new(items::SADDLE, 1));
                let genre = match kind { WindowKind::Mount => mk::UMA, WindowKind::Pack => mk::ROBA, WindowKind::Llama => mk::KAMOSHIKA, _ => mk::RAKUDA };
                c.bete = Some(super::cases::Bete { modele: crate::models::model_index(genre, 0), parures: crate::models::gear_boxes(genre, kind != WindowKind::Llama, 0, n > 2, None), nom: "Yuki".into() });
            }
            _ => {}
        }
        l.push(c);
    }
    l
}
pub(super) fn banc(kind: WindowKind) -> Box<dyn Banc> {
    match kind {
        WindowKind::Crafter => Box::new(Automate::default()),
        WindowKind::Mount | WindowKind::Pack | WindowKind::Llama | WindowKind::Camel => Box::new(Harnais::default()),
        _ => Box::new(Rangement::default()),
    }
}
