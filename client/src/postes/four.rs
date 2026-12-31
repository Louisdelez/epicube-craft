//! Le four, le gril, la cuve : on les voit coupes par le milieu, avec leurs braises, leur air et leur chaleur. On y tire la porte, la
//! prise d'air et la cle de la cheminee ; on y jette du charbon, on y pose ce qui cuit.
use super::batisse::{touche, Batisse, Coupe};
use super::{anneau, chaleur, degres, duree, etiquette, Banc, Lache, Lien, Regard, Sac};
use crate::bureau::Commun;
use crate::fenetres::{mot, mots, num, Coul, Dessin, Genre, Gui, Rect};
use crate::gfx::{Vtx, NO_TINT};
use crate::theme::*;
use crate::vues::Demande;
use glam::Vec3;
use shared::cuisson;
use shared::items::Stack;
use shared::postes::{self as po, Four, Geste, Poste, Role};
use shared::science::plan::N;
use shared::science::substances::SUBSTANCES;
use std::collections::VecDeque;

const FLAMME: Dessin = ["....#....", "...##....", "...###...", "..####.#.", ".###o###.", ".##ooo##.", ".##ooo##.", "..#ooo#..", "...###..."];
const MODES: [&str; 3] = ["Matière", "Chaleur", "Air"];
/// Les noms de ses plaques.
fn nom_de(r: Role) -> &'static str {
    match r {
        Role::Porte => "Porte",
        Role::Tirage => "Clé de la cheminée",
        Role::Air => "Prise d'air",
    }
}

/// Une plaque que la main tient : son numero, ou elle en etait, ou on la veut (de zero a un), et ce que l'on a deja demande.
struct Tenue {
    quoi: u16,
    s: f32,
    veut: f32,
    dit: (f32, f32),
}

#[derive(Default)]
pub struct Ecran {
    bat: Batisse,
    regard: Option<Regard>,
    sac: Sac,
    mode: usize,
    entier: bool,
    tenue: Option<Tenue>,
    /// La chaleur du four et celle de ses braises, seconde par seconde.
    passe: VecDeque<[f32; 2]>,
    note: f32,
    souffle: f32,
    coup: f32,
    titre: String,
}

/// Ou l'on peut poser ce que la main tient.
#[derive(Clone, Copy, PartialEq)]
enum Cible {
    Foyer,
    Sole,
}

/// Ce que sa sole recoit de chaleur : le creux le plus chaud ou l'on cuit.
fn chaud(f: &Four) -> f32 {
    // La chambre, son foyer, sa cheminee : pas la fente ou glisse une porte.
    let taille = |c: &shared::postes::Creux| c.cases.iter().map(|s| s.1 as u32).sum::<u32>();
    let grand = f.creux.iter().map(taille).max().unwrap_or(0);
    f.creux.iter().filter(|c| c.tas.is_some() || 10 * taille(c) >= grand).map(|c| c.recu).fold(f.dehors, f32::max)
}
fn braises(f: &Four) -> f32 {
    f.creux.iter().filter_map(|c| c.tas.as_ref()).filter(|t| t.braise > 0.0).map(|t| t.t).fold(f.dehors, f32::max)
}
/// Ce qui y brule encore (kg).
fn combustible(f: &Four) -> f32 {
    f.creux.iter().filter_map(|c| c.tas.as_ref()).flat_map(|t| &t.kg).filter(|k| matches!(SUBSTANCES[k.0 as usize].mot, "carbone" | "bois")).map(|k| k.1).sum()
}
fn allume(f: &Four) -> bool {
    f.creux.iter().any(|c| c.tas.as_ref().is_some_and(|t| t.braise > 0.0))
}
/// L'oxygene qui reste la ou il brule.
fn oxygene(f: &Four) -> Option<f32> {
    f.creux.iter().filter(|c| !c.ouvert && c.tas.as_ref().is_some_and(|t| t.braise > 0.0)).map(|c| c.gaz[0]).reduce(f32::min)
}
fn cible(st: &Stack) -> Option<Cible> {
    if cuisson::du(st).is_some() {
        return Some(Cible::Sole);
    }
    (st.id == shared::items::WATER_BUCKET || shared::lots::se_jette(st, false).is_some()).then_some(Cible::Foyer)
}

/// Ce qu'il y a de mieux a faire maintenant.
fn conseil(f: &Four) -> Option<(String, Coul)> {
    let ouvert = |r: Role| f.reglages.iter().find(|x| f.role(x) == r).map(|x| f.ouverte(x));
    let ferme = |r: Role| ouvert(r).is_some_and(|k| k < 0.25);
    let (feu, kg) = (allume(f), combustible(f));
    if f.mets.iter().any(|m| m.trop > 0.15) {
        return Some((mot("Ça brûle : sors-le vite."), ROUGE));
    }
    if f.mets.iter().any(|m| cuisson::du(&m.st).is_none()) {
        return Some((mot("C'est cuit : un clic dessus pour le sortir."), VERT));
    }
    if !feu && kg < 0.05 {
        return Some((mot(if ferme(Role::Porte) { "Tire la porte, puis glisse du charbon ou du bois dans le foyer." } else { "Glisse du charbon ou du bois dans le foyer." }), TEXTE));
    }
    if !feu {
        return Some((mot(if ferme(Role::Air) || ferme(Role::Tirage) { "Ouvre la prise d'air et la clé de la cheminée, puis allume." } else { "Tout est prêt : allume." }), TEXTE));
    }
    if oxygene(f).is_some_and(|o| o < 0.03) && (ferme(Role::Air) || ferme(Role::Tirage)) {
        return Some((mot("Le feu étouffe : donne-lui de l'air."), ORANGE));
    }
    if !ferme(Role::Porte) && ouvert(Role::Porte).is_some() && chaud(f) > 60.0 {
        return Some((mot("Porte ouverte, la chaleur s'en va."), ORANGE));
    }
    if f.reste > 0.0 && f.reste < 900.0 {
        return Some((mots("Plus de feu dans {} : remets du charbon.", &[&duree(f.reste)]), ORANGE));
    }
    if let Some(c) = f.mets.iter().filter_map(|m| cuisson::du(&m.st)).find(|c| (chaud(f) as f64) < c.bas) {
        return Some((mots("Trop froid pour cuire : il faut {}.", &[&degres(c.bas as f32)]), ORANGE));
    }
    None
}

impl Ecran {
    /// Combien elle s'ouvre, dit la main, ou le serveur.
    fn ouverture(&self, f: &Four, r: &po::Reglage) -> f32 {
        self.tenue.as_ref().filter(|t| t.quoi == r.quoi).map_or(f.ouverte(r), |t| t.veut)
    }
    /// Mene une plaque : a la main, on dit ou l'on en est dix fois par seconde.
    fn mener(&mut self, g: &Gui, f: &Four, l: &mut Lien, quoi: u16, veut: f32) {
        let Some(r) = f.reglages.iter().find(|r| r.quoi == quoi) else { return };
        let t = self.tenue.get_or_insert(Tenue { quoi, s: r.s, veut, dit: (-1.0, -1.0) });
        t.veut = veut.clamp(0.0, 1.0);
        if (t.veut - t.dit.1).abs() > 0.004 && g.t - t.dit.0 > 0.1 {
            t.dit = (g.t, t.veut);
            l.geste(Geste::Regler { quoi, v: f.pour_ouvrir(r, t.veut) });
        }
    }
    fn lacher(&mut self, f: &Four, l: &mut Lien) {
        if let Some(t) = self.tenue.take().filter(|t| (t.veut - t.dit.1).abs() > 0.004) {
            if let Some(r) = f.reglages.iter().find(|r| r.quoi == t.quoi) {
                l.geste(Geste::Regler { quoi: t.quoi, v: f.pour_ouvrir(r, t.veut) });
            }
        }
    }

    // ---------------------------------------------------------------- la vue

    /// Le milieu de ce creux, son plus bas et son plus haut (en cubes).
    fn milieu(&self, f: &Four, c: &po::Creux) -> (Vec3, f32, f32) {
        let (mut s, mut n, mut bas, mut haut) = (Vec3::ZERO, 0.0f32, f32::MAX, 0.0f32);
        for p in self.bat.cubes_du_creux(&f.blocs, c) {
            s += Vec3::new(p[0] as f32 + 0.5, p[1] as f32 + 0.5, p[2] as f32 + 0.5);
            n += 1.0;
            (bas, haut) = (bas.min(p[1] as f32), haut.max(p[1] as f32 + 1.0));
        }
        if n == 0.0 { (Vec3::from(self.bat.dims().map(|x| x as f32 / 2.0)), 0.0, 1.0) } else { (s / n, bas, haut) }
    }
    /// Le foyer et la sole, dans la scene : ou les montrer, ou y lacher les choses.
    fn places(&self, f: &Four) -> [Vec3; 2] {
        let grand = |c: &&po::Creux| c.cases.iter().map(|x| x.1 as u32).sum::<u32>();
        let feu = f.creux.iter().filter(|c| c.tas.as_ref().is_some_and(|t| !t.kg.is_empty())).max_by_key(grand).or_else(|| f.creux.iter().max_by_key(grand));
        let cuit = f.creux.iter().max_by(|a, b| (a.recu * (grand(a).min(400)) as f32).total_cmp(&(b.recu * (grand(b).min(400)) as f32)));
        let (a, b) = (feu.map_or((Vec3::ZERO, 0.0, 1.0), |c| self.milieu(f, c)), cuit.map_or((Vec3::ZERO, 0.0, 1.0), |c| self.milieu(f, c)));
        let sole = b.1 + (b.2 - b.1) * 0.52;
        [Vec3::new(a.0.x, a.1 + 1.6, a.0.z), Vec3::new(b.0.x, sole.max(a.1 + 4.5), b.0.z)]
    }

    fn vue(&mut self, g: &mut Gui, r: Rect, f: &Four, l: &mut Lien) -> Option<Cible> {
        let principal = f.creux.iter().max_by_key(|c| c.cases.iter().map(|x| x.1 as u32).sum::<u32>());
        let milieu = principal.map_or(Vec3::splat(8.0), |c| self.milieu(f, c).0);
        let dims = self.bat.dims();
        if self.regard.is_none() {
            // De trois quarts, la porte a gauche : la coupe montre le foyer, la porte et la cheminee d'un coup.
            let d = f.porte().map_or(Vec3::Z, |p| self.bat.en_cubes(p.ou) - milieu);
            self.regard = Some(Regard::neuf(dims, d.x.atan2(d.z) + 1.02, -0.36));
        }
        // Ce que la souris vise : une plaque d'abord.
        let porte = self.sac.porte().is_some();
        let oeil = self.regard.as_ref().unwrap().oeil;
        let vp = oeil.vp(r[2], r[3]);
        let rayon = crate::scene::rayon(&oeil, r, g.inp.mouse);
        let sur = g.sur(r);
        let axe = |k: usize| [Vec3::X, Vec3::Y, Vec3::Z][k];
        let vise = (sur && !porte && self.tenue.is_none()).then(|| self.bat.plaques.iter().filter_map(|p| {
            let s = f.reglages.iter().find(|x| x.quoi == p.quoi)?.s;
            let d = axe(p.axe) * s * N as f32;
            let e = Vec3::splat(0.6);
            touche(oeil.ou, rayon, (p.boite.0 + d - e, p.boite.1 + d + e)).map(|t| (t, p.quoi))
        }).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)).flatten();
        if let Some(q) = vise.filter(|_| g.inp.lmb_click) {
            let s = f.reglages.iter().find(|x| x.quoi == q).map_or(0.0, |x| x.s);
            let k = f.reglages.iter().find(|x| x.quoi == q).map_or(0.0, |x| f.ouverte(x));
            (g.mem.tenu, g.mem.pris) = (num("plaque", q as usize), g.inp.mouse);
            self.tenue = Some(Tenue { quoi: q, s, veut: k, dit: (-1.0, k) });
        }
        if let Some((q, s0)) = self.tenue.as_ref().map(|t| (t.quoi, t.s)).filter(|t| g.mem.tenu == num("plaque", t.0 as usize)) {
            // De combien la souris l'a menee, le long de sa glissiere telle qu'on la voit.
            if let (Some(p), Some(x)) = (self.bat.plaques.iter().find(|p| p.quoi == q), f.reglages.iter().find(|x| x.quoi == q)) {
                let c = (p.boite.0 + p.boite.1) / 2.0 + axe(p.axe) * s0 * N as f32;
                if let (Some(a), Some(b)) = (crate::scene::a_l_ecran(&vp, r, c), crate::scene::a_l_ecran(&vp, r, c + axe(p.axe))) {
                    let d = (b.0 - a.0, b.1 - a.1);
                    let n = (d.0 * d.0 + d.1 * d.1).max(0.5);
                    let m = ((g.inp.mouse.0 - g.mem.pris.0) * d.0 + (g.inp.mouse.1 - g.mem.pris.1) * d.1) / n / N as f32;
                    let loin = if x.bornes.0.abs() > x.bornes.1.abs() { x.bornes.0 } else { x.bornes.1 };
                    self.mener(g, f, l, q, (s0 + m) / if loin.abs() > 1e-4 { loin } else { 1.0 });
                }
            }
        }
        if vise.is_some() || self.tenue.is_some() {
            g.curseur = 1;
        }
        let vers = -oeil.regard();
        let mut coupe = self.bat.couper(vers, milieu, self.entier);
        // La chaleur moyenne de sa matiere.
        let (mut s, mut n) = (0.0, 0.0f32);
        for b in &f.blocs {
            for t in b.2.chaud.iter().filter(|t| **t > 0) {
                (s, n) = (s + *t as f32 - 273.15, n + 1.0);
            }
        }
        let corps = if n > 0.0 { s / n } else { f.dehors };
        let t: Vec<f32> = f.creux.iter().map(|c| c.t.max(c.recu * 0.9)).collect();
        let carte = self.mode == 1;
        let mut lots: Vec<_> = self.bat.murs(&t, f.dehors, corps, carte).into_iter().collect();
        lots.push(sol(dims));
        let (mut vif, mut clair) = (Vec::new(), Vec::new());
        for p in &self.bat.plaques {
            let Some(x) = f.reglages.iter().find(|x| x.quoi == p.quoi) else { continue };
            let t = f.blocs.get(x.bloc as usize).and_then(|b| b.2.chaud.get(x.morceau as usize)).map_or(f.dehors, |t| *t as f32 - 273.15);
            self.bat.pousser_plaque(&mut vif, p, x.s, t, carte, vise == Some(p.quoi) || self.tenue.as_ref().is_some_and(|t| t.quoi == p.quoi));
        }
        self.dedans(&mut vif, &mut clair, f, coupe.as_ref());
        if self.mode == 2 {
            self.air(&mut clair, f, g.t, -vers);
        }
        self.flammes(&mut clair, f, g.t, vers, coupe.take());
        crate::scene::vue(g, r, Demande { rect: [0; 4], vp, fond: [0.055, 0.075, 0.115], lots, vif, vif_clair: clair, dessus: Vec::new() });
        self.par_dessus(g, r, f, l, vise)
    }

    /// Ce que tiennent ses creux : les braises, le minerai, l'eau.
    fn dedans(&self, vif: &mut Vec<Vtx>, clair: &mut Vec<Vtx>, f: &Four, coupe: Option<&Coupe>) {
        for (p, art, etat) in &f.blocs {
            let Some(v) = crate::pieces::vue(*art) else { continue };
            let (tour, coin) = (shared::science::tour_de(*art), self.bat.coin(*p));
            let (mut a, mut b) = (Vec::new(), Vec::new());
            crate::pieces::pousser_tas(&mut a, &v, Vec3::ZERO, tour, etat, [255; 4]);
            crate::pieces::pousser_eau(&mut b, &v, Vec3::ZERO, tour, etat, [255; 4]);
            for (de, vers) in [(a, &mut *vif), (b, &mut *clair)] {
                for t in de.chunks_exact(6) {
                    let mut q: [Vtx; 6] = std::array::from_fn(|k| t[k]);
                    q.iter_mut().for_each(|x| x.pos = (coin + Vec3::from(x.pos) * N as f32).to_array());
                    let m = q.iter().fold(Vec3::ZERO, |s, x| s + Vec3::from(x.pos)) / 6.0;
                    if coupe.is_none_or(|c| c.garde(m)) {
                        vers.extend(q);
                    }
                }
            }
        }
    }
    /// Les langues de feu au-dessus des braises.
    fn flammes(&self, out: &mut Vec<Vtx>, f: &Four, t: f32, vers: Vec3, coupe: Option<Coupe>) {
        let cote = Vec3::Y.cross(vers).normalize_or(Vec3::X);
        for c in f.creux.iter().filter(|c| c.tas.as_ref().is_some_and(|t| t.braise > 0.02 && t.t > 350.0)) {
            let tas = c.tas.as_ref().unwrap();
            let l: Vec<[usize; 3]> = self.bat.cubes_du_creux(&f.blocs, c).collect();
            let bas = l.iter().map(|p| p[1]).min().unwrap_or(0);
            let etat = &f.blocs[c.bloc as usize].2;
            let haut = etat.tas.iter().map(|t| t.morceaux.max(t.bain)).fold(0.0, f32::max) * N as f32 + self.bat.coin(f.blocs[c.bloc as usize].0).y;
            let sol: Vec<&[usize; 3]> = l.iter().filter(|p| p[1] == bas.max(haut as usize)).collect();
            if sol.is_empty() {
                continue;
            }
            // Plus il brule, plus elles montent ; sans air, elles se couchent.
            let force = (f.watts / 30_000.0).sqrt().clamp(0.25, 1.4) * if c.ouvert { 1.0 } else { (c.gaz[0] / 0.05).clamp(0.35, 1.0) } * (1.0 + 1.2 * self.souffle);
            let n = (sol.len() / 3).clamp(3, 26);
            for k in 0..n {
                let h = |z: usize| crate::pixels::art::rnd(k as i32 * 7 + z as i32, z as i32 * 13, 4127);
                let p = sol[(k * sol.len() / n + (h(5) * 3.0) as usize) % sol.len()];
                let pied = Vec3::new(p[0] as f32 + 0.2 + 0.6 * h(1), haut.max(bas as f32) - 0.1, p[2] as f32 + 0.2 + 0.6 * h(2));
                if coupe.is_some_and(|c| !c.garde(pied)) {
                    continue;
                }
                let vie = (t * (1.3 + h(3)) + h(4) * 9.0).fract();
                let danse = (t * (5.0 + 4.0 * h(3)) + 20.0 * h(4)).sin();
                let (large, monte) = (0.32 + 0.3 * h(6), (1.4 + 2.6 * h(7)) * force * (0.55 + 0.45 * danse) * (1.0 - 0.4 * vie));
                let pointe = pied + Vec3::Y * monte.max(0.3) + cote * danse * 0.35;
                let chaude = ((tas.t - 500.0) / 700.0).clamp(0.0, 1.0);
                let (a, z) = ([1.0, 0.82, 0.38 + 0.4 * chaude, 0.72], [1.0, 0.36 + 0.3 * chaude, 0.08, 0.0]);
                quad(out, [pied - cote * large, pied + cote * large, pointe, pointe], [a, a, z, z]);
                quad(out, [pied - cote * large * 0.45, pied + cote * large * 0.45, pied + (pointe - pied) * 0.55, pied + (pointe - pied) * 0.55], [[1.0, 0.95, 0.75, 0.85], [1.0, 0.95, 0.75, 0.85], a, a]);
            }
        }
    }
    /// L'air qui passe : des filets qui suivent chaque courant, bleus quand il est froid, rouges quand il est chaud.
    fn air(&self, out: &mut Vec<Vtx>, f: &Four, t: f32, regard: Vec3) {
        for (k, c) in f.courants.iter().enumerate().filter(|c| c.1.debit.abs() > 0.02) {
            let ici = self.bat.en_cubes(c.ou);
            let droit = Vec3::from(c.vers).normalize_or(Vec3::Y);
            let (de, a, sens) = if c.debit > 0.0 { (c.a, c.b, 1.0) } else { (c.b, c.a, -1.0) };
            let bout = |v: u8, s: f32| match f.creux.get(v as usize) {
                Some(x) if v != 255 => (self.milieu(f, x).0, x.t),
                // Au-dehors, l'air chaud monte.
                _ => (ici + droit * s * 7.0 + if s * sens > 0.0 { Vec3::Y * 2.5 } else { Vec3::ZERO }, f.dehors),
            };
            let ((p0, t0), (p2, _)) = (bout(de, -sens), bout(a, sens));
            let couleur = chaleur(t0);
            let courbe = |u: f32| { let v = 1.0 - u; p0 * v * v + ici * 2.0 * u * v + p2 * u * u };
            let passe = |u: f32| if u < 0.5 { p0.lerp(ici, u * 2.0).lerp(courbe(u), 0.35) } else { ici.lerp(p2, u * 2.0 - 1.0).lerp(courbe(u), 0.35) };
            let n = (3.0 + c.debit.abs().sqrt() * 2.2).min(16.0) as usize;
            let allure = (0.18 + c.vite.abs() * 0.22).min(1.1);
            let etale = (c.aire.sqrt() * N as f32 * 0.42).min(3.5);
            for z in 0..n {
                let h = |q: i32| crate::pixels::art::rnd(k as i32 * 31 + z as i32, q, 5209) - 0.5;
                let u = (t * allure * (0.85 + 0.3 * (h(3) + 0.5)) + z as f32 / n as f32).fract();
                let e = Vec3::new(h(0), h(1), h(2)) * 2.0 * etale * (1.0 - 0.45 * (1.0 - (2.0 * u - 1.0).abs()));
                let (p, q) = (passe(u) + e, passe((u + 0.07).min(1.0)) + e);
                let cote = (q - p).cross(regard).normalize_or(Vec3::X) * 0.13;
                let fin = (4.0 * u * (1.0 - u)).min(1.0);
                let vif = [couleur[0] * 0.55 + 0.45, couleur[1] * 0.55 + 0.45, couleur[2] * 0.55 + 0.45, 0.85 * fin];
                quad(out, [p - cote, p + cote, q + cote, q - cote], [[vif[0], vif[1], vif[2], 0.0], [vif[0], vif[1], vif[2], 0.0], vif, vif]);
            }
        }
    }

    /// Ce qui s'ecrit sur la vue, et ce que l'on y prend.
    fn par_dessus(&mut self, g: &mut Gui, r: Rect, f: &Four, l: &mut Lien, vise: Option<u16>) -> Option<Cible> {
        let vp = self.regard.as_ref().unwrap().oeil.vp(r[2], r[3]);
        let ou = |p: Vec3| crate::scene::a_l_ecran(&vp, r, p);
        let places = self.places(f);
        // Ce qui cuit, chaque chose a sa place, sa cuisson autour d'elle.
        let c = g.p(18.0);
        let mut pris = false;
        if let Some((x, y)) = ou(places[1]) {
            let n = f.mets.len();
            let par = n.clamp(1, 5);
            for (k, m) in f.mets.iter().enumerate() {
                let (i, j) = (k % par, k / par);
                let du_rang = (n - j * par).min(par) as f32;
                let p = (x + (i as f32 - (du_rang - 1.0) / 2.0) * (c + g.p(7.0)), y - j as f32 * (c + g.p(7.0)));
                let q = [p.0 - c / 2.0, p.1 - c / 2.0, c, c];
                let cuit = cuisson::du(&m.st);
                let teinte = if m.trop > 0.02 { ROUGE } else if cuit.is_none() { VERT } else { chaleur(chaud(f)) };
                g.ui.disc(p.0, p.1, c * 0.72, g.k, voile(NUIT, if g.sur(q) { 0.85 } else { 0.55 }));
                g.ui.item(q[0] + g.p(1.5), q[1] + g.p(1.5), c - g.p(3.0), &m.st);
                anneau(g, p, c * 0.78, if m.trop > 0.02 { m.trop } else if cuit.is_none() { 1.0 } else { m.fait }, teinte);
                let nom = crate::kinchaku::label(&m.st);
                let t = match cuit {
                    None => mots("{} : prêt. Un clic pour le prendre.", &[&nom]),
                    Some(q) if (chaud(f) as f64) < q.bas => mots("{} : trop froid, il faut {}.", &[&nom, &degres(q.bas as f32)]),
                    Some(q) => {
                        let v = q.allure(chaud(f) as f64) as f32 * f.vite.max(0.01);
                        mots("{} : cuit à {} %, encore {}.", &[&nom, &format!("{:.0}", 100.0 * m.fait), &duree((1.0 - m.fait) / v.max(1e-9))])
                    }
                };
                g.aide(num("met", k), q, &t);
                if g.clic(q) && self.sac.porte().is_none() {
                    l.geste(Geste::Prendre { ou: po::SOLE + k as u16, part: self.sac.part });
                    pris = true;
                }
            }
        }
        // Ou lacher ce que l'on porte.
        let mut but = None;
        if let Some(st) = self.sac.porte().copied() {
            let va = cible(&st);
            for (k, x) in [Cible::Foyer, Cible::Sole].into_iter().enumerate().filter(|x| Some(x.1) == va) {
                if let Some(p) = ou(places[k]) {
                    let ici = g.sur(r);
                    let e = g.p(16.0) + (g.t * 5.0).sin() * g.p(1.5);
                    g.ui.disc(p.0, p.1, e, g.k, voile(if ici { JAUNE } else { BLEU }, 0.28));
                    anneau(g, p, e, 1.0, if ici { JAUNE } else { BLEU });
                    etiquette(g, r, (p.0, p.1 + e + g.p(8.0)), &mot(if x == Cible::Foyer { "Dans le foyer" } else { "Sur la sole" }), ici);
                    if ici {
                        but = Some(x);
                    }
                }
            }
        } else {
            // Ses plaques disent leur nom.
            for p in &self.bat.plaques {
                let Some(x) = f.reglages.iter().find(|x| x.quoi == p.quoi) else { continue };
                let vive = vise == Some(p.quoi) || self.tenue.as_ref().is_some_and(|t| t.quoi == p.quoi);
                let m = (p.boite.0 + p.boite.1) / 2.0 + [Vec3::X, Vec3::Y, Vec3::Z][p.axe] * x.s * N as f32;
                if let Some(e) = ou(m).filter(|_| vive) {
                    let t = format!("{} · {:.0} %", mot(nom_de(f.role(x))), 100.0 * self.ouverture(f, x));
                    etiquette(g, r, (e.0, e.1 - g.p(16.0)), &t, true);
                }
            }
            if let Some(p) = ou(places[0]).filter(|_| self.mode != 2) {
                let kg = combustible(f);
                if allume(f) || kg > 0.05 {
                    let t = if allume(f) { format!("{} · {}", shared::lots::kilos(kg as f64), degres(braises(f))) } else { shared::lots::kilos(kg as f64) };
                    etiquette(g, r, (p.0, p.1 + g.p(13.0)), &t, false);
                }
            }
        }
        // En haut : ce que l'on regarde.
        let (mut x, y, h) = (r[0] + g.p(5.0), r[1] + g.p(5.0), g.p(14.0));
        let mut boutons = false;
        for (k, n) in MODES.iter().enumerate() {
            let t = mot(n);
            let q = [x, y, g.large(&t) + g.p(12.0), h];
            boutons |= g.sur(q);
            if g.bouton(q, &t, if self.mode == k { Genre::Choisi } else { Genre::Simple }) {
                self.mode = k;
            }
            x += q[2] + g.p(2.0);
        }
        let t = mot("En coupe");
        let q = [x + g.p(5.0), y, g.large(&t) + g.p(12.0), h];
        boutons |= g.sur(q);
        if g.bouton(q, &t, if self.entier { Genre::Simple } else { Genre::Choisi }) {
            self.entier = !self.entier;
        }
        // Une echelle, sous la carte de chaleur.
        if self.mode == 1 {
            let (ll, lh) = (g.p(120.0), g.p(5.0));
            let q = [r[0] + g.p(8.0), r[1] + g.p(26.0), ll, lh];
            for k in 0..60 {
                g.plein([q[0] + ll * k as f32 / 60.0, q[1], ll / 60.0 + 1.0, lh], chaleur(k as f32 * 1500.0 / 60.0));
            }
            for (k, t) in [(0.0, "0"), (0.333, "500"), (0.667, "1000"), (1.0, "1500 °C")] {
                g.txt((q[0] + ll * k).floor(), q[1] + lh + g.p(2.0), t, DOUX);
            }
        }
        if let Some((t, c)) = conseil(f) {
            super::conseiller(g, r, &t, c);
        }
        let libre = !boutons && !pris && vise.is_none() && self.tenue.is_none() && self.sac.porte().is_none();
        self.regard.as_mut().unwrap().suivre(g, r, libre);
        but
    }

    // ---------------------------------------------------------------- les instruments

    fn panneau(&mut self, g: &mut Gui, r: Rect, f: &Four, l: &mut Lien, b: &mut Commun) {
        g.plein(r, FOND);
        g.plein([r[0], r[1], (g.k * 0.5).max(1.0), r[3]], FILET);
        let (x, w) = (r[0] + g.p(8.0), r[2] - g.p(16.0));
        let mut y = r[1] + g.p(6.0);
        let (ici, br) = (chaud(f), braises(f));
        // Sa chaleur, en grand, et le temps du monde.
        let t = degres(ici);
        g.ui.plat(x, y, 2.0 * g.k, 1, &t, if ici > 45.0 { chaleur(ici.max(300.0)) } else { TEXTE });
        super::vitesse(g, [x + w - g.p(50.0), y + g.p(1.0), g.p(50.0), g.p(13.0)], f.vite, b);
        y += g.p(20.0);
        // Le thermometre : ce que l'on fait a chaque chaleur.
        let h = (r[3] * 0.30).clamp(g.p(74.0), g.p(150.0));
        const MAX: f32 = 1600.0;
        let tube = [x + g.p(2.0), y, g.p(7.0), h];
        g.rond([tube[0] - g.k, tube[1] - g.k, tube[2] + 2.0 * g.k, tube[3] + 2.0 * g.k], 4.0, CREUX);
        let y_de = |t: f32| y + h * (1.0 - (t / MAX).clamp(0.0, 1.0).powf(0.8));
        let haut = y_de(ici);
        let mut z = y + h;
        while z > haut {
            let e = (g.k * 1.5).min(z - haut);
            let part: f32 = 1.0 - (z - e / 2.0 - y) / h;
            g.plein([tube[0], z - e, tube[2], e], chaleur(part.powf(1.25) * MAX));
            z -= e;
        }
        let mut dernier = f32::MAX;
        for (t, n) in po::REPERES {
            let yy = y_de(t);
            if dernier - yy < 9.0 * g.k {
                continue;
            }
            dernier = yy;
            let on = ici >= t;
            g.plein([tube[0] + tube[2], yy, g.p(4.0), g.k.max(1.0)], if on { TEXTE } else { PALE });
            let d = format!("{t:.0}");
            g.txt(tube[0] + tube[2] + g.p(6.0), yy - 4.0 * g.k, &d, if on { TEXTE } else { PALE });
            g.dans([tube[0] + tube[2] + g.p(30.0), yy - 5.0 * g.k, w - g.p(42.0), 10.0 * g.k], &mot(n), if on { DOUX } else { PALE }, false);
        }
        if br > f.dehors + 5.0 {
            // Les braises : un trait de feu.
            let yy = y_de(br);
            g.plein([tube[0] - g.p(3.0), yy - g.k, tube[2] + g.p(6.0), 2.0 * g.k], ORANGE);
            g.aide(num("braises", 0), [tube[0] - g.p(4.0), yy - g.p(4.0), tube[2] + g.p(8.0), g.p(8.0)], &mots("Braises : {}", &[&degres(br)]));
        }
        y += h + g.p(6.0);
        // Ce qu'il a fait ces dernieres minutes.
        let ec = [x, y, w, g.p(30.0)];
        g.rond(ec, 4.0, CREUX);
        let max = self.passe.iter().flatten().copied().fold(120.0, f32::max) * 1.08;
        for (k, c) in [(1, voile(ORANGE, 0.75)), (0, TEXTE)] {
            let pts: Vec<[f32; 2]> = self.passe.iter().enumerate().map(|(i, v)| [ec[0] + ec[2] * i as f32 / 180.0, ec[1] + ec[3] - g.k - (ec[3] - 3.0 * g.k) * (v[k] / max).clamp(0.0, 1.0)]).collect();
            for p in pts.windows(2) {
                let e = g.k * 0.6;
                g.ui.quad4([[p[0][0], p[0][1] - e], [p[1][0], p[1][1] - e], [p[1][0], p[1][1] + e], [p[0][0], p[0][1] + e]], [crate::ui::Ui::white(); 4], [c; 4]);
            }
        }
        g.aide(num("courbe", 0), ec, &mot("En blanc le four, en orange les braises"));
        y += ec[3] + g.p(6.0);
        // Ses plaques.
        let mut l_: Vec<&po::Reglage> = f.reglages.iter().collect();
        l_.sort_by_key(|x| f.role(x) as u8);
        for x_ in l_ {
            let mut v = self.ouverture(f, x_);
            g.dans([x, y, w - g.p(26.0), g.p(9.0)], &mot(nom_de(f.role(x_))), DOUX, false);
            let t = format!("{:.0} %", 100.0 * v);
            let lt = g.large(&t);
            g.txt(x + w - lt, y + g.k, &t, TEXTE);
            let id = num("reglage", x_.quoi as usize);
            let bouge = g.glissiere(id, [x + g.p(3.0), y + g.p(9.0), w - g.p(6.0), g.p(9.0)], &mut v);
            if bouge || g.mem.tenu == id {
                self.mener(g, f, l, x_.quoi, v);
            }
            y += g.p(20.0);
        }
        y += g.p(1.0);
        // Le feu, en une ligne ou deux.
        let (feu, kg) = (allume(f), combustible(f));
        if feu {
            let mut dire = |g: &mut Gui, nom: &str, v: String, c: Coul| {
                g.dans([x, y, w, g.p(10.0)], &mot(nom), DOUX, false);
                let lt = g.large(&v);
                g.txt(x + w - lt, y + g.k, &v, c);
                y += g.p(11.0);
            };
            dire(g, "Feu", format!("{} kW", crate::atelier::nombre((f.watts / 1000.0) as f64)), TEXTE);
            dire(g, "Durée du charbon", if f.reste > 0.0 { duree(f.reste) } else { "—".into() }, if f.reste > 900.0 { TEXTE } else { ORANGE });
            if let Some(o) = oxygene(f) {
                dire(g, "Oxygène", format!("{:.0} %", 100.0 * o), if o < 0.03 { ORANGE } else { TEXTE });
                let co = f.creux.iter().map(|c| c.gaz[2]).fold(0.0, f32::max);
                if co > 0.004 {
                    dire(g, "Oxyde de carbone", format!("{:.1} %", 100.0 * co), ORANGE);
                }
            }
            if f.tirage > 0.2 {
                dire(g, "Tirage", format!("{} Pa", crate::atelier::nombre(f.tirage as f64)), TEXTE);
            }
        }
        // Ce qu'il y a d'autre dans le foyer : du minerai, du metal.
        for c in f.creux.iter().filter_map(|c| c.tas.as_ref()) {
            for (k, kg, fondu) in c.kg.iter().filter(|k| k.1 > 0.02 && !matches!(SUBSTANCES[k.0 as usize].mot, "carbone" | "bois")).take(5) {
                let v = shared::lots::kilos(*kg as f64);
                let lt = g.large(&v);
                let n = crate::redire(SUBSTANCES[*k as usize].nom.to_string());
                g.dans([x, y, w - lt - g.p(4.0), g.p(10.0)], &if *fondu > 0.5 { mots("{}, fondu", &[&n]) } else { n }, DOUX, false);
                g.txt(x + w - lt, y + g.k, &v, if *fondu > 0.5 { ORANGE } else { TEXTE });
                y += g.p(11.0);
            }
        }
        // Les gestes.
        let (h, bas) = (g.p(17.0), r[1] + r[3] - g.p(6.0));
        let demi = (w - g.p(4.0)) / 2.0;
        let tas = f.creux.iter().any(|c| c.tas.as_ref().is_some_and(|t| t.kg.iter().map(|k| k.1).sum::<f32>() > 0.05));
        if !feu {
            if g.bouton([x, bas - h, w, h], &mot("Allumer"), if kg > 0.05 { Genre::Fort } else { Genre::Eteint }) {
                l.geste(Geste::Agir { quoi: po::ALLUMER, force: 1.0, x: 0.0, y: 0.0 });
            }
        } else {
            let q = [x, bas - h, w, h];
            g.aide(num("souffler", 0), q, &mot("Maintiens pour pomper : plus d'air, plus de chaleur."));
            if g.bouton(q, &mot("Souffler"), Genre::Simple) {
                g.mem.tenu = num("soufflet", 0);
                self.coup = 0.0;
            }
            // Un coup de soufflet toutes les quatre dixiemes de seconde.
            if g.mem.tenu == num("soufflet", 0) && g.inp.lmb {
                self.coup -= g.dt;
                if self.coup <= 0.0 {
                    self.coup = 0.4;
                    self.souffle = 1.0;
                    l.geste(Geste::Agir { quoi: po::SOUFFLER, force: 1.0, x: 0.0, y: 0.0 });
                }
            }
        }
        if tas && g.bouton([x, bas - 2.0 * h - g.p(3.0), demi, h], &mot("Vider le foyer"), Genre::Simple) {
            l.geste(Geste::Prendre { ou: po::FOYER, part: self.sac.part });
        }
        if !f.mets.is_empty() {
            let q = [x + if tas { demi + g.p(4.0) } else { 0.0 }, bas - 2.0 * h - g.p(3.0), demi, h];
            if g.bouton(q, &mot("Tout sortir"), Genre::Simple) {
                (0..f.mets.len()).rev().for_each(|k| l.geste(Geste::Prendre { ou: po::SOLE + k as u16, part: po::Part::Tout }));
            }
        }
    }
}

impl Banc for Ecran {
    fn nom(&self) -> String {
        self.titre.clone()
    }
    fn icone(&self) -> &'static Dessin {
        &FLAMME
    }
    fn image(&mut self, g: &mut Gui, r: Rect, b: &mut Commun, l: &mut Lien) {
        let Some(Poste::Four(f)) = b.poste.clone() else { return };
        let f = &*f;
        self.bat.lire(&f.blocs, &f.creux, &f.reglages);
        self.titre = f.blocs.first().and_then(|b| crate::pieces::nom(b.1)).map_or_else(|| mot("Four"), crate::redire);
        self.note -= g.dt;
        self.souffle = (self.souffle - g.dt * 2.0).max(0.0);
        if self.note <= 0.0 {
            self.note = 1.0;
            self.passe.push_back([chaud(f), braises(f)]);
            if self.passe.len() > 180 {
                self.passe.pop_front();
            }
        }
        if !g.inp.lmb {
            self.lacher(f, l);
        }
        let (lp, hs) = (g.p(super::Colonne::LARGE).min(r[2] * 0.42), g.p(Sac::HAUT));
        let scene = [r[0], r[1], r[2] - lp, r[3] - hs];
        g.debut(scene);
        let but = self.vue(g, scene, f, l);
        g.fin();
        self.panneau(g, [r[0] + r[2] - lp, r[1], lp, r[3] - hs], f, l, b);
        let lache = self.sac.image(g, [r[0], r[1] + r[3] - hs, r[2], hs], &b.inv, &|st| cible(st).is_some(), "Rien ici qui brûle ou qui cuise : du bois, du charbon, un plat, du minerai…");
        if let Some(Lache { case, st, clic }) = lache {
            // Lache sur la vue, ou d'un simple clic : la chose va ou elle sert.
            if let Some(x) = if clic { cible(&st) } else { but.or_else(|| cible(&st).filter(|_| crate::fenetres::dedans(g.inp.mouse, scene))) } {
                l.geste(Geste::Mettre { case, part: self.sac.part, ou: if x == Cible::Foyer { po::FOYER } else { po::SOLE } });
            }
        }
        self.sac.main(g);
    }
}

/// Un quadrilatere d'une couleur par coin.
pub fn quad(out: &mut Vec<Vtx>, p: [Vec3; 4], c: [Coul; 4]) {
    let uv = crate::ui::Ui::white();
    let c = c.map(|c| c.map(|x| (x.clamp(0.0, 1.0) * 255.0) as u8));
    // Vu des deux cotes : le tuyau ne trie pas les faces.
    for k in [0, 1, 2, 0, 2, 3] {
        out.push(Vtx { pos: p[k].to_array(), uv, color: c[k], light: [255; 4], tint: NO_TINT });
    }
}
/// La terre battue ou il est pose.
fn sol(dims: [usize; 3]) -> crate::vues::Lot {
    static SOLS: std::sync::Mutex<Vec<([usize; 3], crate::vues::Lot)>> = std::sync::Mutex::new(Vec::new());
    let mut l = SOLS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(s) = l.iter().find(|s| s.0 == dims) {
        return s.1.clone();
    }
    let mut v = Vec::new();
    let d = Vec3::from(dims.map(|x| x as f32));
    let m = Vec3::new(d.x / 2.0, 0.0, d.z / 2.0);
    let rayon = d.x.max(d.z) * 1.15;
    const N: usize = 48;
    for k in 0..N {
        let p = |k: usize| { let a = k as f32 / N as f32 * std::f32::consts::TAU; m + Vec3::new(a.cos() * rayon, -0.03, a.sin() * rayon) };
        let (c, e) = ([0.20, 0.235, 0.30, 1.0], [0.055, 0.075, 0.115, 1.0]);
        quad(&mut v, [m - Vec3::Y * 0.03, m - Vec3::Y * 0.03, p(k), p(k + 1)], [c, c, e, e]);
    }
    let s = crate::scene::lot((v, Vec::new()));
    if l.len() > 32 {
        l.clear();
    }
    l.push((dims, s.clone()));
    s
}

/// Un four de terre comme le serveur le dirait : froid et vide, ou en plein feu avec un pain et un pot sur la sole.
#[cfg(test)]
pub fn essai(feu: bool) -> Four {
    use shared::proto::{PieceVue, TasVu};
    let plan = shared::ro::plan_du_four(shared::blocks::FURNACE).unwrap();
    let art = crate::pieces::four(shared::blocks::FURNACE, 0).unwrap();
    let an = shared::science::Analyse::de(plan).unwrap();
    let mut cases: Vec<(u16, u16)> = Vec::new();
    for i in (0..N * N * N).filter(|i| plan.cases[*i] == 0) {
        match cases.last_mut().filter(|c| c.0 + c.1 == i as u16 && i % N != 0) {
            Some(c) => c.1 += 1,
            None => cases.push((i as u16, 1)),
        }
    }
    let mut reglages = Vec::new();
    for (k, m) in an.morceaux.iter().enumerate() {
        if plan.corps[plan.cases[m.cases[0] as usize] as usize - 1].forme != shared::science::plan::Forme::Coulisse {
            continue;
        }
        let (mut a, mut b) = ([f32::MAX; 3], [f32::MIN; 3]);
        for i in &m.cases {
            let p = shared::science::plan::milieu(*i as usize);
            for j in 0..3 {
                (a[j], b[j]) = (a[j].min(p[j] as f32 - 1.0 / 32.0), b[j].max(p[j] as f32 + 1.0 / 32.0));
            }
        }
        reglages.push(po::Reglage { quoi: reglages.len() as u16, bloc: 0, morceau: k as u16, axe: 0, s: if feu { 0.12 } else { 0.0 }, bornes: (0.0, 0.25), ou: [0, 1, 2].map(|j| (a[j] + b[j]) / 2.0), taille: [0, 1, 2].map(|j| b[j] - a[j]) });
    }
    let bas = cases[0].0;
    let v = PieceVue { pos: [0; 3], rotor: None, chaud: vec![if feu { 700 } else { 290 }; an.morceaux.len()], glisses: Vec::new(), eaux: Vec::new(), mets: Vec::new(), tas: if feu { vec![TasVu { case: bas, morceaux: 0.2, bain: 0.0, t: 1300, solide: shared::science::substances::de("carbone") as u8 + 1, fondu: 0, feu: true }] } else { Vec::new() } };
    let tas = feu.then(|| po::Tas { t: 1030.0, braise: 0.8, kg: vec![(shared::science::substances::de("carbone") as u8, 3.0, 0.0), (shared::science::substances::de("fer") as u8, 1.0, 0.0)] });
    let t = if feu { 640.0 } else { 14.0 };
    let met = |id, fait, trop| po::Met { bloc: 0, st: Stack::new(id, 2), fait, trop };
    Four {
        pos: [3, 5, -2],
        blocs: vec![([0; 3], art, v)],
        creux: vec![po::Creux { bloc: 0, t, recu: t, gaz: [0.02, 0.1, 0.01, 0.02], cases, tas, ..Default::default() }],
        courants: if feu { vec![po::Courant { a: 0, b: 255, ou: [0.5, 0.1, 1.0], vers: [0.0, 0.0, 1.0], aire: 0.03, debit: -9.0, vite: -1.2 }, po::Courant { a: 0, b: 255, ou: [0.5, 1.0, 0.5], vers: [0.0, 1.0, 0.0], aire: 0.03, debit: 9.4, vite: 3.0 }] } else { Vec::new() },
        reglages,
        mets: if feu { vec![met(shared::items::RAW_MEAT, 0.4, 0.0), met(shared::items::NENDO_BALL, 0.1, 0.0), met(shared::items::COOKED_MEAT, 1.0, 0.3)] } else { Vec::new() },
        dehors: 14.0,
        vite: 60.0,
        watts: if feu { 21_000.0 } else { 0.0 },
        reste: if feu { 4000.0 } else { 0.0 },
        tirage: if feu { 3.2 } else { 0.0 },
        place: (6.0, 8.0),
    }
}
