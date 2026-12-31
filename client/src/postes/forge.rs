//! La forge : l'enclume et son marteau, la meule et sa manivelle, les bains de trempe. La piece reste a la pince : on la met au feu, on
//! l'en sort, on frappe la ou il manque du metal, on la plonge, on l'affute a son angle. Rien ne se fait sans le geste.
use super::chose::{longueur, poser, Pose};
use super::meca::{self, acier, mat, uni, Meca};
use super::{anneau, chaleur, degres, etiquette, Banc, Colonne, Lache, Lien, Main, Regard, Sac, Volee};
use crate::bureau::Commun;
use crate::fenetres::{dedans, mot, mots, num, Coul, Dessin, Genre, Gui, Rect};
use crate::theme::*;
use crate::vues::Demande;
use glam::{Mat4, Quat, Vec3};
use shared::ench;
use shared::forge as fo;
use shared::items::{self, Stack};
use shared::lots;
use shared::postes::{self as po, Forge, Geste, Poste};
use shared::proto::ClientMsg;
use shared::{apport as ap, blocks};
use std::f32::consts::FRAC_PI_2;

const MARTEAU: Dessin = [".........", ".######..", ".#######.", ".######..", "...##....", "...##....", "...##....", "...##....", "...##...."];
/// Le temps de lever le marteau au plus haut (s), et celui de sa chute.
const LEVER: f32 = 0.55;
const CHUTE: f32 = 0.09;
/// Le temps d'un plongeon (s).
const PLONGEON: f32 = 1.6;

#[derive(Default)]
pub struct Ecran {
    regard: Option<Regard>,
    sac: Sac,
    main: Main,
    volee: Volee,
    /// De combien le marteau est leve, au-dessus d'ou ; et depuis quand il est retombe.
    leve: f32,
    vise: f32,
    tombe: f32,
    etincelles: Vec<(Vec3, Vec3, f32)>,
    /// La ou l'on voit la piece : elle y va, elle ne saute pas.
    ici: Option<Vec3>,
    /// Le bain ou elle plonge, et depuis quand.
    bain: Option<(usize, f32)>,
    nom: String,
    nomme: Option<(items::Id, u64)>,
    bloc: Option<blocks::B>,
}

/// Ou l'on peut mettre la piece : le geste, son nom, le point, ce qu'il en faut toucher.
struct Lieu {
    geste: Geste,
    nom: &'static str,
    ou: Vec3,
    large: f32,
    place: Option<u8>,
}
fn regler(v: f32) -> Geste {
    Geste::Regler { quoi: po::OU, v }
}
/// Le haut de l'enclume, le bord du tonneau, le coeur du feu : tout se mesure de la.
const TABLE: f32 = 14.0;
const FEU_ENCLUME: Vec3 = Vec3::new(18.0, 7.6, -4.0);
const FEU_BAC: Vec3 = Vec3::new(-11.0, 7.6, -7.0);
const ROUE: Vec3 = Vec3::new(0.0, 11.0, 0.0);
const RAYON: f32 = 7.0;
const BACS: [(f32, &str, [f32; 3]); 3] = [(-10.0, "Eau", [0.24, 0.46, 0.62]), (0.0, "Eau salée", [0.50, 0.66, 0.68]), (10.0, "Huile", [0.56, 0.37, 0.09])];

fn lieux(b: blocks::B) -> Vec<Lieu> {
    match b {
        blocks::ANVIL => vec![
            Lieu { geste: regler(1.0), nom: "Dans le feu", ou: FEU_ENCLUME, large: 5.0, place: Some(po::COEUR) },
            Lieu { geste: regler(0.0), nom: "Sur l'enclume", ou: Vec3::new(0.0, TABLE, 0.0), large: 5.0, place: Some(po::DEHORS) },
        ],
        blocks::ENCHANT_TABLE => {
            let mut l = vec![
                Lieu { geste: regler(1.0), nom: "Dans le feu", ou: FEU_BAC, large: 4.0, place: Some(po::COEUR) },
                Lieu { geste: regler(0.5), nom: "Au-dessus des braises", ou: FEU_BAC + Vec3::Y * 8.5, large: 4.0, place: Some(po::BORD) },
                Lieu { geste: regler(0.0), nom: "À l'air", ou: Vec3::new(10.0, 10.6, -7.0), large: 5.0, place: Some(po::DEHORS) },
            ];
            l.extend(BACS.iter().enumerate().map(|(k, (x, nom, _))| Lieu { geste: Geste::Agir { quoi: po::PLONGER, force: 1.0, x: k as f32, y: 0.0 }, nom, ou: Vec3::new(*x, 8.0, 7.0), large: 3.6, place: None }));
            l
        }
        _ => Vec::new(),
    }
}
fn cadrage(b: blocks::B) -> (Vec3, f32, f32, f32) {
    match b {
        blocks::ANVIL => (Vec3::new(5.5, 11.0, 0.0), 26.0, 0.10, -0.42),
        blocks::TOISHI => (Vec3::new(3.0, 11.0, 0.0), 26.0, 0.16, -0.12),
        _ => (Vec3::new(0.0, 8.6, 0.0), 27.0, 0.0, -0.44),
    }
}
/// La ou la lame touche la pierre, sa tangente et sa normale.
fn contact() -> (Vec3, Vec3, Vec3) {
    let a = 40f32.to_radians();
    (ROUE + Vec3::new(a.sin(), a.cos(), 0.0) * RAYON, Vec3::new(a.cos(), -a.sin(), 0.0), Vec3::new(a.sin(), a.cos(), 0.0))
}

/// Un foyer de forge : ses braises ont la couleur du vrai feu d'a cote ; eteint, il est gris.
fn foyer(d: &mut Meca, clair: &mut Meca, o: Vec3, feu: f32, t: f32, vers: Vec3) {
    let brique = mat("brique");
    let (x, z, h) = (o.x, o.z, o.y - 1.6);
    d.boite([x - 6.0, 0.0, z - 4.6], [x + 6.0, h, z + 4.6], brique);
    for (a, b) in [([x - 6.0, h, z - 4.6], [x + 6.0, h + 2.2, z - 3.4]), ([x - 6.0, h, z - 3.4], [x - 4.8, h + 1.4, z + 4.6]), ([x + 4.8, h, z - 3.4], [x + 6.0, h + 1.4, z + 4.6]), ([x - 4.8, h, z + 3.6], [x + 4.8, h + 0.9, z + 4.6])] {
        d.boite(a, b, brique);
    }
    let r = |k: i32, z: i32| crate::pixels::art::rnd(k * 5 + z, z * 11, 6113);
    let vif = feu > 250.0;
    let mut pieds = Vec::new();
    for k in 0..64 {
        let q = Vec3::new(x + (r(k, 0) - 0.5) * 8.8, h + 0.4 + (k % 4) as f32 * 0.28, z + (r(k, 1) - 0.5) * 6.4);
        let tt = if vif { feu * (0.72 + 0.32 * r(k, 3)) } else { 20.0 };
        d.boule(q, 0.7 + 0.45 * r(k, 2), uni(0.10, 0.10, 0.11).chaud(tt));
        if vif && k % 5 == 0 {
            pieds.push(q + Vec3::Y * 0.4);
        }
    }
    if vif {
        let f = ((feu - 250.0) / 900.0).clamp(0.2, 1.2);
        meca::flammes(&mut clair.v, &pieds, t, vers, 0.5 + 0.6 * f, f);
    }
}
/// Un tonneau cercle, et ce qu'il tient.
fn tonneau(d: &mut Meca, o: Vec3, c: [f32; 3]) {
    let bois = mat("chene");
    d.tour(o, Vec3::Y, &[(0.0, 0.0), (3.3, 0.0), (3.9, 3.6), (3.6, 7.2), (3.1, 7.2), (3.3, 5.0)], bois);
    for (y, r) in [(1.0, 3.55), (5.8, 3.82)] {
        d.tour(o + Vec3::Y * y, Vec3::Y, &[(r, 0.0), (r + 0.14, 0.0), (r + 0.14, 0.7), (r, 0.7)], acier());
    }
    d.tour(o, Vec3::Y, &[(3.2, 6.1), (0.0, 6.1)], uni(c[0], c[1], c[2]).luit(0.25));
}

impl Ecran {
    fn scene(&self, e: &Forge, b: &mut Commun, t: f32, vers: Vec3, angle: f32) -> (Vec<crate::gfx::Vtx>, Vec<crate::gfx::Vtx>) {
        let (mut d, mut clair) = (Meca::default(), Meca::default());
        let haut = cadrage(e.bloc).1;
        meca::sol(&mut d.v, &mut clair.v, haut * 1.7, (haut * 0.62, haut * 0.42));
        let (chene, fer) = (mat("chene"), acier());
        let piece = e.piece.map(|p| p.1);
        let ici = self.ici.unwrap_or(Vec3::Y * TABLE);
        match e.bloc {
            blocks::ANVIL => {
                // Son billot, son pied, sa taille, sa table et sa bigorne.
                d.tour([0.0, 0.0, 0.0], Vec3::Y, &[(4.6, 0.0), (4.3, 8.4), (0.0, 8.4)], chene);
                for y in [1.6, 6.2] {
                    d.tour([0.0, y, 0.0], Vec3::Y, &[(4.5, 0.0), (4.7, 0.0), (4.66, 0.8), (4.4, 0.8)], fer);
                }
                d.boite([-3.4, 8.4, -2.2], [3.4, 9.6, 2.2], fer);
                d.boite([-1.9, 9.6, -1.3], [1.9, 11.4, 1.3], fer);
                d.boite([-4.2, 11.4, -1.7], [5.2, TABLE, 1.7], fer);
                d.boite([-5.4, 11.8, -1.4], [-4.2, 13.5, 1.4], fer);
                d.tour([-5.4, 12.5, 0.0], Vec3::NEG_X, &[(1.25, 0.0), (1.1, 1.8), (0.7, 3.8), (0.0, 5.6)], fer);
                foyer(&mut d, &mut clair, FEU_ENCLUME, e.feu, t, vers);
                // Un petit billot, pour ce que l'on y soude.
                d.tour([-12.5, 0.0, 3.0], Vec3::Y, &[(3.2, 0.0), (3.0, 6.0), (0.0, 6.0)], mat("pin"));
                if let Some((_, st)) = e.motif {
                    // Le gabarit du motif, sur un second.
                    d.tour([-12.5, 0.0, -5.5], Vec3::Y, &[(3.2, 0.0), (3.0, 6.0), (0.0, 6.0)], mat("pin"));
                    d.dans(Mat4::from_translation(Vec3::new(-12.5, 6.0, -5.5)), |d| poser(&mut b.vitrine, d, &st, Pose::Couchee, 5.0, 20.0));
                }
                if let Some((_, st)) = e.apport {
                    d.dans(Mat4::from_translation(Vec3::new(-12.5, 6.0, 3.0)), |d| poser(&mut b.vitrine, d, &st, Pose::Couchee, 5.0, 20.0));
                }
                // Le marteau : il suit la main, il tombe quand elle lache.
                let chute = (self.tombe / CHUTE).min(1.0);
                let y = TABLE + 1.1 + if self.leve > 0.0 { 2.4 + 6.5 * self.leve } else { 2.4 * (chute - 1.0).max(0.0) + if self.tombe > 0.35 { 2.4 } else { 0.0 } };
                let m = Mat4::from_translation(Vec3::new(self.vise, y, 0.0)) * Mat4::from_rotation_x(-0.5 * self.leve);
                d.dans(m, |d| {
                    d.boite([-0.95, -0.95, -1.7], [0.95, 0.95, 1.7], fer);
                    d.tour([0.0, 0.0, 1.2], Vec3::Z, &[(0.32, 0.0), (0.38, 6.0), (0.46, 11.0), (0.0, 11.3)], chene);
                });
            }
            blocks::TOISHI => {
                // Le bati, son auge, la pierre et sa manivelle.
                for (x, z) in [(-7.0, -3.2), (7.0, -3.2), (-7.0, 3.2), (7.0, 3.2)] {
                    d.tube([x * 1.12, 0.0, z * 1.15], [x * 0.8, 10.2, z * 0.85], 0.7, chene);
                }
                for z in [-2.9, 2.9] {
                    d.boite([-8.0, 9.8, z - 0.6], [8.0, 11.2, z + 0.6], chene);
                }
                d.boite([-7.4, 2.8, -2.2], [7.4, 3.4, 2.2], chene);
                for (a, c) in [([-7.4, 3.4, -2.2], [7.4, 6.4, -1.7]), ([-7.4, 3.4, 1.7], [7.4, 6.4, 2.2]), ([-7.4, 3.4, -1.7], [-6.9, 6.4, 1.7]), ([6.9, 3.4, -1.7], [7.4, 6.4, 1.7])] {
                    d.boite(a, c, chene);
                }
                d.boite([-6.9, 3.4, -1.7], [6.9, 5.2, 1.7], uni(0.22, 0.38, 0.48));
                let gres = mat("granite").teinte(1.10, 0.96, 0.78);
                d.dans(Mat4::from_translation(ROUE) * Mat4::from_rotation_z(-angle), |d| {
                    d.tour([0.0, 0.0, -1.1], Vec3::Z, &[(0.0, 0.0), (RAYON - 0.2, 0.0), (RAYON, 0.2), (RAYON, 2.0), (RAYON - 0.2, 2.2), (0.0, 2.2)], gres);
                    // Un trait sur la pierre : on voit qu'elle tourne.
                    d.boite([1.6, -0.18, -1.16], [5.8, 0.18, 1.16], uni(0.42, 0.36, 0.30));
                    d.boite([-0.9, -0.9, -3.6], [0.9, 0.9, 3.4], fer);
                });
                // Le bidon qui goutte.
                d.tube([-5.6, 10.6, -2.9], [-5.6, 23.0, -2.9], 0.4, fer);
                d.tour([-3.6, 21.4, -0.4], Vec3::Y, &[(0.0, 0.0), (1.9, 0.0), (1.9, 3.4), (2.05, 3.4), (2.05, 3.7), (1.7, 3.7)], mat("cuivre"));
                d.tube([-3.6, 21.6, -0.4], [-2.4, 20.6, 0.0], 0.28, mat("cuivre"));
                if e.filet {
                    for k in 0..9 {
                        let u = ((t * 2.6 + k as f32 / 9.0).fract()).powi(2);
                        clair.boule([-2.3, 20.4 - 2.9 * u, 0.0], 0.16, uni(0.62, 0.80, 0.95).luit(0.5).voile(0.8));
                    }
                    d.tour([0.0, 11.0, -1.16], Vec3::Z, &[(RAYON + 0.03, 0.1), (RAYON + 0.03, 2.2)], uni(0.34, 0.42, 0.48).luit(0.1));
                }
            }
            _ => {
                foyer(&mut d, &mut clair, FEU_BAC, e.feu, t, vers);
                // Une grille au-dessus des braises, pour le revenu.
                let g = FEU_BAC + Vec3::Y * 8.2;
                for k in 0..7 {
                    let x = g.x - 5.0 + k as f32 * 10.0 / 6.0;
                    d.tube([x, g.y, g.z - 4.2], [x, g.y, g.z + 4.2], 0.16, fer);
                }
                for (x, z) in [(-5.6, -4.2), (5.6, -4.2), (-5.6, 4.2), (5.6, 4.2)] {
                    d.tube([g.x + x, FEU_BAC.y - 1.6, g.z + z], [g.x + x, g.y + 0.2, g.z + z], 0.24, fer);
                }
                for z in [-4.2, 4.2] {
                    d.tube([g.x - 5.8, g.y, g.z + z], [g.x + 5.8, g.y, g.z + z], 0.24, fer);
                }
                // La table ou elle refroidit.
                d.boite([2.0, 9.4, -10.4], [18.0, 10.6, -3.6], chene);
                for (x, z) in [(3.0, -9.6), (17.0, -9.6), (3.0, -4.4), (17.0, -4.4)] {
                    d.boite([x - 0.6, 0.0, z - 0.6], [x + 0.6, 9.4, z + 0.6], chene);
                }
                for (x, _, c) in BACS {
                    tonneau(&mut d, Vec3::new(x, 0.0, 7.0), c);
                }
                if let Some((k, _)) = self.bain.filter(|_| e.piece.is_some()) {
                    let o = Vec3::new(BACS[k].0, 6.4, 7.0);
                    let c = if k == 2 { [0.30, 0.28, 0.25, 0.42] } else { [0.95, 0.97, 1.0, 0.40] };
                    meca::bouffees(&mut clair.v, &[o, o + Vec3::new(1.2, 0.0, 0.6)], t * 2.6, vers, (10.0, 4.0), c);
                }
            }
        }
        if let Some(st) = piece {
            let long = longueur(&st);
            let m = if e.bloc == blocks::TOISHI {
                // Le bout touche la pierre, le manche vient vers la main ; l'angle est le vrai.
                let (p, tan, nor) = contact();
                let a = self.main.lire(po::ANGLE, (e.angle - po::ANGLES.0) / (po::ANGLES.1 - po::ANGLES.0));
                let a = (po::ANGLES.0 + (po::ANGLES.1 - po::ANGLES.0) * a).to_radians();
                let vers = tan * a.cos() + nor * a.sin();
                let x = -vers;
                let y = Vec3::Z.cross(x);
                let recul = 0.25 - 0.25 * self.main.lire(po::APPUI, e.appui);
                Mat4::from_cols(x.extend(0.0), y.extend(0.0), Vec3::Z.extend(0.0), (p + nor * recul + vers * long * 0.47).extend(1.0))
            } else if let Some((_, q)) = self.bain {
                // Elle plonge le bout en avant, et remonte.
                let u = (q / PLONGEON).clamp(0.0, 1.0);
                let bas = (u * std::f32::consts::PI).sin() * 7.5;
                Mat4::from_translation(ici + Vec3::Y * (long * 0.5 + 1.0 - bas)) * Mat4::from_quat(Quat::from_rotation_z(-FRAC_PI_2))
            } else {
                Mat4::from_translation(ici)
            };
            d.dans(m, |d| poser(&mut b.vitrine, d, &st, if super::chose::longue(&st) || e.bloc != blocks::ANVIL { Pose::Couchee } else { Pose::Debout }, long, e.t));
        }
        // Les etincelles : elles filent, tombent et s'eteignent.
        for (p, v, vie) in &self.etincelles {
            let p = *p + *v * *vie - Vec3::Y * 22.0 * *vie * *vie;
            let q = p - *v * 0.035;
            let e = (p - q).cross(vers).normalize_or(Vec3::Y) * 0.09;
            let a = (1.0 - vie / 0.6).clamp(0.0, 1.0);
            super::four::quad(&mut clair.v, [p - e, p + e, q + e, q - e], [[1.0, 0.92, 0.62, a], [1.0, 0.92, 0.62, a], [1.0, 0.45, 0.10, 0.0], [1.0, 0.45, 0.10, 0.0]]);
        }
        (d.v, clair.v)
    }
    fn jaillir(&mut self, o: Vec3, vers: Vec3, n: usize, t: f32) {
        for k in 0..n {
            let r = |z: i32| crate::pixels::art::rnd(k as i32 * 7 + z, (t * 997.0) as i32, 8123) - 0.5;
            self.etincelles.push((o, vers * (0.6 + r(0)) + Vec3::new(r(1), r(2).abs() + 0.2, r(3)) * 16.0, 0.0));
        }
        let trop = self.etincelles.len().saturating_sub(160);
        self.etincelles.drain(..trop);
    }

    /// Frapper : on leve tant que l'on tient, on lache et il tombe la ou l'on vise.
    fn marteler(&mut self, g: &mut Gui, r: Rect, vp: &Mat4, e: &Forge, l: &mut Lien) -> bool {
        let Some((_, st)) = e.piece.filter(|_| e.bloc == blocks::ANVIL && e.place == po::DEHORS) else { self.leve = 0.0; return false };
        let long = longueur(&st);
        let ou = |x: f32| crate::scene::a_l_ecran(vp, r, Vec3::new((x - 0.5) * long, TABLE + 0.6, 0.0));
        let (Some(a), Some(b)) = (ou(0.0), ou(1.0)) else { return false };
        let (m, d) = (g.inp.mouse, (b.0 - a.0, b.1 - a.1));
        let k = ((m.0 - a.0) * d.0 + (m.1 - a.1) * d.1) / (d.0 * d.0 + d.1 * d.1).max(1.0);
        let loin = (a.0 + d.0 * k.clamp(0.0, 1.0) - m.0).hypot(a.1 + d.1 * k.clamp(0.0, 1.0) - m.1);
        let (id, sur) = (num("marteau", 0), g.sur(r) && self.sac.porte().is_none() && (-0.06..=1.06).contains(&k) && loin < g.p(24.0));
        let k = k.clamp(0.0, 1.0);
        if sur && g.inp.lmb_click && g.mem.tenu == 0 {
            g.mem.tenu = id;
            self.leve = 0.001;
        }
        let tient = self.leve > 0.0;
        if tient || sur {
            self.vise = (k - 0.5) * long;
            g.curseur = 1;
        }
        // Ou il manque du metal : on le lui rend la.
        if (fo::usure(&st) > 0.0 || e.motif.is_some()) && e.apport.is_some() {
            if let Some(p) = ou(fo::creux(e.coups)) {
                anneau(g, p, g.p(9.0) + (g.t * 4.0).sin() * g.p(0.8), 1.0, if e.motif.is_some() || fo::metal(&st).is_none_or(|m| e.t as f64 >= m.bon.0) { VERT } else { DOUX });
            }
        }
        if tient {
            if g.inp.lmb {
                self.leve = (self.leve + g.dt / LEVER).min(1.0);
                if let Some(p) = ou(k) {
                    anneau(g, (p.0, p.1 - g.p(26.0)), g.p(7.0), self.leve, if self.leve >= 1.0 { JAUNE } else { TEXTE });
                }
            } else {
                l.geste(Geste::Agir { quoi: po::FRAPPER, force: self.leve, x: k, y: 0.0 });
                let chaude = (e.t - 500.0).max(0.0) / 500.0;
                self.jaillir(Vec3::new(self.vise, TABLE + 0.8, 0.0), Vec3::Z * 6.0, (chaude * 26.0 * self.leve) as usize, g.t);
                (self.leve, self.tombe) = (0.0, 0.0);
            }
        }
        sur || tient
    }

    fn vue(&mut self, g: &mut Gui, r: Rect, e: &Forge, b: &mut Commun, l: &mut Lien) -> Option<u16> {
        let (centre, haut, lacet, tangage) = cadrage(e.bloc);
        let mut regard = self.regard.take().unwrap_or_else(|| Regard::autour(centre, haut, lacet, tangage));
        let vp = regard.oeil.vp(r[2], r[3]);
        let vers = -regard.oeil.regard();
        let l_ = lieux(e.bloc);
        // La ou est la piece, et le chemin qu'elle prend pour y aller.
        let but = match self.bain {
            Some((k, _)) => Vec3::new(BACS[k].0, 7.4, 7.0),
            None => l_.iter().find(|x| x.place == Some(e.place)).map_or(Vec3::Y * TABLE, |x| x.ou),
        };
        let ici = self.ici.get_or_insert(but);
        *ici = ici.lerp(but, 1.0 - (-g.dt * 9.0).exp());
        if let Some((_, q)) = &mut self.bain {
            *q += g.dt;
            if *q > PLONGEON {
                self.bain = None;
            }
        }
        for s in &mut self.etincelles {
            s.2 += g.dt;
        }
        self.etincelles.retain(|s| s.2 < 0.6);
        self.tombe += g.dt;
        let ou = |p: Vec3| crate::scene::a_l_ecran(&vp, r, p);

        let tours = self.volee.tours_dits;
        let roue = (e.bloc == blocks::TOISHI).then(|| {
            let mut d = Meca::default();
            let o = ROUE + Vec3::Z * 3.9;
            let p = d.manivelle(o, Vec3::Z, 4.6, self.volee.angle);
            (d.v, (o, Vec3::Z, 4.6, p))
        });
        let libre = self.sac.porte().is_none();
        let mut main = match &roue {
            Some((_, m)) => self.volee.suivre(g, r, &vp, Some(*m), libre, l),
            None => false,
        };
        if self.volee.tours_dits != tours && e.piece.is_some() && !e.filet {
            let (p, tan, _) = contact();
            self.jaillir(p, tan * 34.0, 6, g.t);
        }
        main |= self.marteler(g, r, &vp, e, l);
        let (mut vif, clair) = self.scene(e, b, g.t, vers, self.volee.angle);
        if let Some((v, _)) = roue {
            vif.extend(v);
        }
        crate::scene::vue(g, r, Demande { rect: [0; 4], vp, fond: meca::FOND, lots: Vec::new(), vif, vif_clair: clair, dessus: Vec::new() });

        // Ou l'on peut la mettre.
        let mut pris = false;
        let m = g.inp.mouse;
        let vise = l_.iter().filter(|x| x.place != Some(e.place)).filter_map(|x| {
            let (p, bord) = (ou(x.ou)?, ou(x.ou + Vec3::X * x.large)?);
            let rayon = (bord.0 - p.0).hypot(bord.1 - p.1).max(g.p(14.0));
            let loin = (p.0 - m.0).hypot(p.1 - m.1);
            (loin < rayon).then_some((loin / rayon, p, rayon, x))
        }).min_by(|a, b| a.0.total_cmp(&b.0));
        if let (Some((_, p, rayon, x)), true, true) = (vise, e.piece.is_some() && libre && !main && self.bain.is_none() && g.mem.tenu == 0, g.sur(r)) {
            g.curseur = 1;
            anneau(g, p, rayon * 0.8, 1.0, BLEU);
            etiquette(g, r, (p.0, p.1 + rayon * 0.8 + g.p(8.0)), &mot(x.nom), true);
            if g.clic(r) {
                l.geste(x.geste);
                if let Geste::Agir { quoi: po::PLONGER, x, .. } = x.geste {
                    self.bain = Some((x as usize, 0.0));
                }
                pris = true;
            }
        } else if e.bloc == blocks::ENCHANT_TABLE {
            for x in l_.iter().filter(|x| x.place.is_none()) {
                if let Some(p) = ou(x.ou + Vec3::new(0.0, -4.2, 3.9)) {
                    etiquette(g, r, p, &mot(x.nom), false);
                }
            }
        }
        // Ce que la souris porte.
        let mut va = None;
        if let Some(q) = self.sac.porte().copied().and_then(|st| cible(e, &st)) {
            let p = ou(match q { po::APPORT => Vec3::new(-12.5, 7.0, 3.0), po::MOTIF => Vec3::new(-12.5, 7.0, -5.5), _ => but });
            if let Some(p) = p {
                let sur = g.sur(r);
                anneau(g, p, g.p(16.0) + (g.t * 5.0).sin() * g.p(1.5), 1.0, if sur { JAUNE } else { BLEU });
                etiquette(g, r, (p.0, p.1 + g.p(24.0)), &mot(match q { po::APPORT if e.motif.is_some() => "Ce qui s'y incruste", po::APPORT => "De quoi la refaire", po::MOTIF => "Le motif", _ => "Ici" }), sur);
                va = sur.then_some(q);
            }
        }
        if let Some((t, c)) = conseil(e, self.volee.tourne) {
            super::conseiller(g, r, &t, c);
        }
        regard.suivre(g, r, !main && !pris && libre);
        self.regard = Some(regard);
        va
    }

    fn panneau(&mut self, g: &mut Gui, mut o: Colonne, e: &Forge, l: &mut Lien, b: &mut Commun) {
        let Some((_, st)) = e.piece else {
            o.dire(g, "Feu à portée", &if e.feu > 250.0 { degres(e.feu) } else { "—".into() }, if e.feu > 250.0 { TEXTE } else { DOUX });
            return;
        };
        let m = fo::metal(&st);
        // Ce que l'on tient.
        let c = g.p(18.0);
        g.ui.item(o.x, o.y, c, &st);
        g.dans([o.x + c + g.p(5.0), o.y, o.w - c - g.p(5.0), c], &crate::kinchaku::label(&st), TEXTE, false);
        o.y += c + g.p(5.0);
        if e.bloc == blocks::TOISHI {
            self.affutage(g, &mut o, e, &st, l);
        } else {
            if let Some(m) = m {
                g.ui.plat(o.x, o.y, 2.0 * g.k, 1, &degres(e.t), if e.t as f64 > m.bon.1 { ROUGE } else if e.t as f64 >= m.bon.0 { VERT } else { TEXTE });
                o.y += g.p(20.0);
            }
            let vif = e.feu > 250.0;
            if e.bloc == blocks::ANVIL {
                if let Some(m) = m {
                    super::machine::thermometre(g, &mut o, &po::Feu { t: e.t, bon: (m.bon.0 as f32, m.bon.1 as f32), brule: m.bon.1 as f32 + 60.0, ..Default::default() });
                }
                o.dire(g, "Feu à portée", &if vif { degres(e.feu) } else { "—".into() }, if vif { TEXTE } else { DOUX });
                if items::max_dur(st.id) > 0 {
                    jauge(g, &mut o, "État", 1.0 - fo::usure(&st) as f32, None);
                }
                if let Some((_, motif)) = &e.motif {
                    o.dire(g, "Motif", &crate::kinchaku::label(motif), TEXTE);
                    jauge(g, &mut o, "Incrustation", e.grave, None);
                } else if e.manque > 0.004 {
                    o.dire(g, "Métal à rendre", &lots::kilos(e.manque as f64), TEXTE);
                }
                if e.apport.is_some_and(|a| a.1.id == items::MAKIMONO) {
                    jauge(g, &mut o, "Gravure", e.grave, None);
                }
                if e.coups > 0 || e.vaut != 0.0 {
                    let (t, c) = if e.vaut < 0.0 { (mot("Il brûle"), ROUGE) } else { (format!("{:.0} %", 100.0 * e.vaut), if e.vaut > 0.7 { VERT } else if e.vaut > 0.3 { TEXTE } else { ORANGE }) };
                    o.dire(g, "Dernier coup", &t, c);
                }
                // Son nom, au burin.
                o.y += g.p(5.0);
                if self.nomme != Some((st.id, st.name)) {
                    (self.nomme, self.nom) = (Some((st.id, st.name)), crate::kinchaku::label(&st));
                }
                let q = [o.x, o.y, o.w - g.p(46.0), g.p(14.0)];
                let valide = g.champ(num("nom", 0), q, &mut self.nom, &mot("Son nom"), shared::nafuda::MAX_LEN);
                if g.bouton([o.x + o.w - g.p(42.0), o.y, g.p(42.0), g.p(14.0)], &mot("Graver"), Genre::Simple) || valide {
                    l.envois.push(ClientMsg::AnvilName { name: self.nom.clone() });
                    l.geste(Geste::Agir { quoi: po::GRAVER, force: 1.0, x: 0.0, y: 0.0 });
                }
                o.y += g.p(20.0);
            } else {
                self.trempe(g, &mut o, e, &st);
            }
        }
        if o.pied(g, "Reprendre", Genre::Simple) {
            l.geste(Geste::Prendre { ou: po::PIECE, part: po::Part::Tout });
        }
        if e.motif.is_some() && o.pied(g, "Ôter le motif", Genre::Simple) {
            l.geste(Geste::Prendre { ou: po::MOTIF, part: po::Part::Tout });
        }
        let _ = b;
    }
    /// La trempe : ou l'on en est de sa durete, de sa tenacite, et la couleur du revenu.
    fn trempe(&mut self, g: &mut Gui, o: &mut Colonne, e: &Forge, st: &Stack) {
        // La chaleur, avec les couleurs que l'on cherche : celles du revenu, puis le rouge.
        let q = [o.x, o.y, o.w, g.p(8.0)];
        let max = 1000.0;
        let x = |t: f32| q[0] + q[2] * (t / max).clamp(0.0, 1.0);
        g.rond(q, 4.0, CREUX);
        for k in 0..60 {
            let (a, t) = (q[0] + q[2] * k as f32 / 60.0, max * k as f32 / 60.0);
            let c = if (150.0..345.0).contains(&t) { let c = fo::couleur(t).1; [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, 1.0] } else if t > 550.0 { chaleur(t) } else { PANNEAU };
            g.plein([a, q[1], q[2] / 60.0 + 0.5, q[3]], c);
        }
        let cx = x(e.t);
        g.plein([cx - g.k, q[1] - g.p(2.0), 2.0 * g.k, q[3] + g.p(4.0)], TEXTE);
        g.aide(num("couleurs", 0), q, &mot("Au rouge, l'acier se change et peut durcir. Entre 150 et 340 °C, il revient : jaune, brun, violet, bleu."));
        o.y += g.p(15.0);
        let vif = e.feu > 250.0;
        o.dire(g, "Feu à portée", &if vif { degres(e.feu) } else { "—".into() }, if vif { TEXTE } else { DOUX });
        let c = e.corps.unwrap_or(fo::DOUX);
        jauge(g, o, "Dureté", ((c.hrc - 15.0) / 52.0).clamp(0.0, 1.0), Some(format!("{:.0} HRC", c.hrc)));
        jauge(g, o, "Ténacité", c.tenace, None);
        if c.grain > 0.05 {
            jauge(g, o, "Grain grossi", c.grain, None);
        }
        if e.corps.is_some() && c.revenu > 120.0 {
            let (nom, v) = fo::couleur(c.revenu);
            o.dire(g, "Revenu", &mot(nom), [v[0] as f32 / 255.0, v[1] as f32 / 255.0, v[2] as f32 / 255.0, 1.0]);
        }
        // Ce que cela lui donne.
        o.y += g.p(3.0);
        for (k, niv) in st.ench.list() {
            let nom = match k {
                ench::SHARPNESS => "Tranchant",
                ench::EFFICIENCY => "Mordant",
                ench::PROTECTION => "Dureté au choc",
                ench::UNBREAKING => "Tenue",
                _ => continue,
            };
            o.dire(g, nom, &format!("+{niv}"), VERT);
        }
    }
    fn affutage(&mut self, g: &mut Gui, o: &mut Colonne, e: &Forge, st: &Stack, l: &mut Lien) {
        let max = items::max_dur(st.id).max(1) as f32;
        let haut = fo::plafond((st.ench.work() as u32).saturating_sub((e.fil > 0.0) as u32)) as f32;
        jauge(g, o, "Tranchant", st.dur as f32 / max, None);
        // Jusqu'ou la pierre peut la refaire.
        let y = o.y - g.p(6.5);
        g.plein([o.x + o.w * haut, y, g.k.max(1.0), g.p(4.0)], JAUNE);
        g.aide(num("haut", 0), [o.x, y - g.p(10.0), o.w, g.p(14.0)], &mot("Chaque affûtage mange un peu de la lame : le trait dit jusqu'où la pierre peut encore la refaire."));
        o.dire(g, "Lame", &degres(e.t), if e.t as f64 > fo::BLEUIT * 0.7 { ORANGE } else { TEXTE });
        o.y += g.p(4.0);
        let de = |v: f32| po::ANGLES.0 + (po::ANGLES.1 - po::ANGLES.0) * v;
        let mut v = self.main.lire(po::ANGLE, (e.angle - po::ANGLES.0) / (po::ANGLES.1 - po::ANGLES.0));
        let dit = format!("{:.0}°", de(v));
        if o.registre(g, num("reglage", 0), "Angle", &dit, &mut v) {
            self.main.tenir(g, l, po::ANGLE, v);
        }
        let mut v = self.main.lire(po::APPUI, e.appui);
        let dit = format!("{:.0} %", 100.0 * v);
        if o.registre(g, num("reglage", 1), "Appui", &dit, &mut v) {
            self.main.tenir(g, l, po::APPUI, v);
        }
        if o.pied(g, if e.filet { "Couper l'eau" } else { "Ouvrir l'eau" }, if e.filet { Genre::Simple } else { Genre::Fort }) {
            l.geste(Geste::Regler { quoi: po::FILET, v: if e.filet { 0.0 } else { 1.0 } });
        }
    }
}
/// Une part de zero a un, son nom au-dessus.
fn jauge(g: &mut Gui, o: &mut Colonne, nom: &str, v: f32, dit: Option<String>) {
    let v = v.clamp(0.0, 1.0);
    let t = dit.unwrap_or_else(|| format!("{:.0} %", 100.0 * v));
    o.dire(g, nom, &t, TEXTE);
    let q = [o.x, o.y - g.p(1.0), o.w, g.p(3.0)];
    g.rond(q, 1.5, CREUX);
    g.rond([q[0], q[1], q[2] * v, q[3]], 1.5, if v > 0.6 { VERT } else if v > 0.25 { JAUNE } else { ORANGE });
    o.y += g.p(6.0);
}

/// Ou va cette chose.
fn cible(e: &Forge, st: &Stack) -> Option<u16> {
    match e.bloc {
        blocks::TOISHI => fo::s_affute(st).then_some(po::PIECE),
        blocks::ENCHANT_TABLE => (items::max_dur(st.id) > 0 && fo::metal(st).is_some_and(|m| m.acier)).then_some(po::PIECE),
        _ => {
            let Some((_, p)) = e.piece else { return (items::max_dur(st.id) > 0 || st.id == items::NAFUDA || st.id == items::MAKIMONO).then_some(po::PIECE) };
            if shared::kajiba::accepts(0, st.id) {
                return Some(po::MOTIF);
            }
            if st.id == items::MAKIMONO && !st.ench.is_empty() || e.motif.is_some() && shared::kajiba::accepts(2, st.id) {
                return Some(po::APPORT);
            }
            let meme = fo::metal(&p).is_some_and(|m| fo::metal(st).is_some_and(|a| a.quoi == m.quoi));
            let matiere = items::repair_item(p.id).is_some_and(|q| shared::craft::fits(q, st.id));
            if meme || matiere || st.id == p.id || st.id == ap::SOUDURE && items::lame(p.id) { Some(po::APPORT) } else { (items::max_dur(st.id) > 0 || st.id == items::NAFUDA).then_some(po::PIECE) }
        }
    }
}

/// Ce qu'il y a de mieux a faire maintenant.
fn conseil(e: &Forge, tourne: bool) -> Option<(String, Coul)> {
    let dire = |t: &str, c: Coul| Some((mot(t), c));
    let Some((_, st)) = e.piece else {
        return dire(match e.bloc {
            blocks::TOISHI => "Prends un outil ou une arme de métal dans ton sac.",
            blocks::ENCHANT_TABLE => "Prends un outil, une arme ou une armure d'acier dans ton sac.",
            _ => "Prends ce que tu veux réparer dans ton sac.",
        }, TEXTE);
    };
    let (m, vif) = (fo::metal(&st), e.feu > 250.0);
    match e.bloc {
        blocks::TOISHI => {
            let (ecart, haut) = (e.angle as f64 - fo::angle(st.id), fo::plafond(st.ench.work() as u32) * items::max_dur(st.id) as f64);
            if e.fil >= 1.0 {
                return dire("Son fil est refait.", VERT);
            }
            if e.fil <= 0.0 && st.dur as f64 >= haut {
                return dire("La pierre n'en tirera pas mieux : rends-lui du métal à l'enclume.", ORANGE);
            }
            if ecart.abs() > 7.0 {
                return dire(if ecart < 0.0 { "Trop couchée : relève-la." } else { "Trop droite : couche-la." }, ORANGE);
            }
            if !e.filet && e.t > 90.0 {
                return dire("Elle chauffe : ouvre l'eau, ou appuie moins.", ORANGE);
            }
            if tourne { None } else { dire("Tiens la manivelle et tourne.", TEXTE) }
        }
        blocks::ENCHANT_TABLE => {
            if e.fendue {
                return dire("Elle s'est fendue. L'huile est plus douce que l'eau ; répare-la à l'enclume.", ORANGE);
            }
            if let Some(c) = e.corps.filter(|_| e.t < fo::ROUGE.0 as f32) {
                if c.hrc < 40.0 && c.revenu < 150.0 {
                    return dire("Elle est restée douce : il fallait le rouge cerise.", ORANGE);
                }
                return if c.tenace < 0.25 {
                    dire("Dure, mais cassante : fais-la revenir au-dessus des braises.", TEXTE)
                } else if e.place != po::DEHORS {
                    let (nom, _) = fo::couleur(e.t);
                    Some((mots("Elle passe au {} : sors-la à la couleur que tu veux.", &[&mot(nom)]), JAUNE))
                } else {
                    dire("Jaune, elle tranche ; bleue, elle tient. Elle est prête.", VERT)
                };
            }
            if !vif {
                return dire("Pas de feu à portée : allume un four à trois pas d'ici.", ORANGE);
            }
            if e.t < fo::ROUGE.0 as f32 {
                return if e.place == po::COEUR { dire("Attends le rouge cerise, vers 800 °C.", DOUX) } else { dire("Mets-la dans le feu.", TEXTE) };
            }
            if e.t > 900.0 { dire("Trop chaude : son grain grossit. Plonge-la !", ROUGE) } else if e.t as f64 >= fo::ROUGE.1 - 15.0 { dire("Rouge cerise : plonge-la !", VERT) } else { dire("Encore un peu.", DOUX) }
        }
        _ => {
            if e.motif.is_some() {
                return if e.apport.is_none() { dire("Pose à côté le métal ou la pierre à y incruster.", TEXTE) } else { dire("À froid, à petits coups : lève le marteau, lâche sur l'anneau.", VERT) };
            }
            let parchemin = e.apport.is_some_and(|a| a.1.id == items::MAKIMONO);
            if fo::usure(&st) <= 0.0 && !parchemin {
                return dire(if items::max_dur(st.id) > 0 { "Elle est à neuf." } else { "Grave-lui un nom." }, DOUX);
            }
            if e.apport.is_none() && e.pret <= 0.0 {
                return Some(match m {
                    Some(m) => (mots("Pose à côté de quoi la refaire : du {}.", &[&mot(shared::science::substances::SUBSTANCES[m.quoi].nom).to_lowercase()]), TEXTE),
                    None => (mot("Pose à côté de quoi la refaire."), TEXTE),
                });
            }
            let Some(m) = m.filter(|_| !parchemin && e.apport.is_none_or(|a| fo::metal(&a.1).is_some())) else { return dire("Tiens le clic pour lever le marteau, lâche sur l'anneau.", TEXTE) };
            if e.t as f64 > m.bon.1 + 60.0 {
                return dire("Trop chaude : elle brûle. Sors-la du feu !", ROUGE);
            }
            if e.t as f64 >= m.bon.0 {
                return if e.place == po::DEHORS { dire("Tiens le clic pour lever le marteau, lâche sur l'anneau.", VERT) } else { dire("Elle est à point : sors-la et frappe.", VERT) };
            }
            if !vif {
                return dire("Pas de feu à portée : allume un four à trois pas d'ici.", ORANGE);
            }
            if e.place == po::DEHORS { dire("Trop froide : remets-la au feu.", TEXTE) } else { Some((mots("Elle chauffe : il lui faut {}.", &[&degres(m.bon.0 as f32)]), DOUX)) }
        }
    }
}

impl Banc for Ecran {
    fn nom(&self) -> String {
        self.bloc.map_or(String::new(), |b| items::name(b as items::Id))
    }
    fn icone(&self) -> &'static Dessin {
        &MARTEAU
    }
    fn image(&mut self, g: &mut Gui, r: Rect, b: &mut Commun, l: &mut Lien) {
        let Some(Poste::Forge(e)) = b.poste.clone() else { return };
        let e = &*e;
        if self.bloc != Some(e.bloc) {
            *self = Ecran { bloc: Some(e.bloc), tombe: 9.0, ..Default::default() };
        }
        self.main.suivre(g, l);
        let hs = g.p(Sac::HAUT);
        let (o, scene) = Colonne::a_droite(g, [r[0], r[1], r[2], r[3] - hs]);
        g.debut(scene);
        let but = self.vue(g, scene, e, b, l);
        g.fin();
        self.panneau(g, o, e, l, b);
        let tenus = [e.piece.map(|p| p.0), e.apport.map(|p| p.0), e.motif.map(|p| p.0)];
        // Ce que l'on travaille est deja la : le sac ne le montre plus.
        let mut inv = b.inv.clone();
        for k in tenus.into_iter().flatten() {
            if let Some(s) = inv.get_mut(k as usize) {
                *s = None;
            }
        }
        let lache = self.sac.seul(g, [r[0], r[1] + r[3] - hs, r[2], hs], &inv, &|st| cible(e, st).is_some(), "Rien ici pour la forge.");
        if let Some(Lache { case, st, clic }) = lache {
            if let Some(ou) = if clic { cible(e, &st) } else { but.or_else(|| cible(e, &st).filter(|_| dedans(g.inp.mouse, scene))) } {
                l.geste(Geste::Mettre { case, part: self.sac.part, ou });
            }
        }
        self.sac.main(g);
    }
}

#[cfg(test)]
pub const TOUTES: [blocks::B; 3] = [blocks::ANVIL, blocks::ENCHANT_TABLE, blocks::TOISHI];
#[cfg(test)]
pub fn essai(bloc: blocks::B) -> Forge {
    let epee = Stack { dur: 40, ..Stack::new(items::tool_id(items::SWORD, 2), 1) };
    Forge {
        pos: [2, 4, 9], bloc, dehors: 15.0, piece: Some((0, epee)), apport: (bloc == blocks::ANVIL).then_some((1, Stack::new(items::IRON_INGOT, 3))),
        t: if bloc == blocks::TOISHI { 60.0 } else { 890.0 }, place: po::DEHORS, feu: 1050.0, coups: 4, vaut: 0.8, manque: 0.12, pret: 0.4,
        corps: (bloc == blocks::ENCHANT_TABLE).then(|| fo::tremper(820.0, 2).0), angle: 22.0, appui: 0.6, filet: true, fil: 0.3, ..Default::default()
    }
}
#[cfg(test)]
pub fn scene_d_essai(bloc: blocks::B, b: &mut Commun) -> (Mat4, Vec<crate::gfx::Vtx>, Vec<crate::gfx::Vtx>) {
    let (centre, haut, lacet, tangage) = cadrage(bloc);
    let o = Regard::autour(centre, haut, lacet, tangage).oeil;
    let e = essai(bloc);
    let ici = lieux(bloc).iter().find(|x| x.place == Some(e.place)).map(|x| x.ou);
    let mut ec = Ecran { ici, leve: 0.5, vise: 2.0, ..Default::default() };
    ec.jaillir(Vec3::new(2.0, TABLE + 0.8, 0.0), Vec3::Z * 6.0, 20, 3.0);
    ec.etincelles.iter_mut().for_each(|s| s.2 = 0.12);
    let (mut vif, clair) = ec.scene(&e, b, 3.7, -o.regard(), 0.6);
    if bloc == blocks::TOISHI {
        let mut d = Meca::default();
        d.manivelle(ROUE + Vec3::Z * 3.9, Vec3::Z, 4.6, 0.6);
        vif.extend(d.v);
    }
    (o.vp(480.0, 440.0), vif, clair)
}
