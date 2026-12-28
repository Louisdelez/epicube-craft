//! Les corps des vraies especes (`shared::planete::especes`) : une trentaine de formes, a la taille et aux teintes de
//! chacune. Une espece qui emprunte le corps d'une bete du jeu en prend le modele, a sa taille, dans ses teintes.
use crate::betes_terre::{aile, homard, poisson, queue, tortue};
use crate::models::{b, feet, legs, pair, pair_r, r, Col, Raw, BLACK, WHITE};
use shared::planete::especes::{Bec, Forme, Sauvage, Vie};

fn col(c: u32) -> Col {
    [(c >> 16) as u8, (c >> 8) as u8, c as u8]
}

/// La couleur, plus claire ou plus sombre.
fn ton(c: Col, k: f32) -> Col {
    c.map(|v| (v as f32 * k).min(255.0) as u8)
}

pub fn brut(s: &Sauvage) -> Option<Vec<Raw>> {
    let mut v = Vec::new();
    let [dos, ventre, marque] = s.robe.unwrap_or([0x8A7A66, 0xC8BAA4, 0x4C4236]).map(col);
    let k = s.famille.taille;
    match s.famille.forme {
        Forme::Comme(e) => {
            v = crate::betes_pays::brut(e).or_else(|| (e < shared::registre::PAYS).then(|| crate::models::raw(e as usize)))?;
            if s.robe.is_some() {
                teindre(&mut v, [dos, ventre, marque]);
            }
        }
        Forme::Oiseau { bec, patte, cou, queue } => oiseau(&mut v, [dos, ventre, marque], bec, patte, cou, queue, matches!(s.famille.vie, Vie::Jour | Vie::Nuit), s.famille.vie == Vie::Nuit),
        Forme::Petit { oreille, queue, touffe, museau } => petit(&mut v, [dos, ventre, marque], oreille, queue, touffe, museau),
        Forme::ChauveSouris => chauve_souris(&mut v, dos, marque),
        Forme::Lezard => lezard(&mut v, dos, ventre, marque, false),
        Forme::Salamandre => lezard(&mut v, dos, ventre, marque, true),
        Forme::Serpent => serpent(&mut v, dos, ventre, marque),
        Forme::Tortue => {
            tortue(&mut v, 0.26, dos, marque, ventre, false);
        }
        Forme::Grenouille => grenouille(&mut v, dos, ventre, marque),
        Forme::Poisson(l, h) => {
            poisson(&mut v, [0.055, 0.1 * h, 0.19 * l], dos, ventre, marque);
            // Une bande a sa marque.
            b(&mut v, [0.0, 0.1 * h + 0.04, 0.05 * l], [0.057, 0.08 * h, 0.022], marque);
        }
        Forme::Requin => requin(&mut v, dos, ventre),
        Forme::Raie => raie(&mut v, dos, ventre, marque),
        Forme::Papillon => papillon(&mut v, dos, ventre, marque),
        Forme::Libellule => libellule(&mut v, dos, ventre, marque),
        Forme::Mouche => mouche(&mut v, dos, ventre, marque),
        Forme::Coleoptere => coleoptere(&mut v, dos, ventre, marque),
        Forme::Fourmi => fourmi(&mut v, dos, marque),
        Forme::Criquet => criquet(&mut v, dos, ventre, marque),
        Forme::Araignee => araignee(&mut v, dos, ventre, marque),
        Forme::Scorpion => scorpion(&mut v, dos, marque),
        Forme::Crabe => crabe(&mut v, dos, ventre, marque),
        Forme::Crevette => {
            homard(&mut v);
            teindre(&mut v, [dos, ventre, marque]);
            echelle(&mut v, 0.6);
        }
        Forme::Escargot => escargot(&mut v, dos, ventre, marque),
        Forme::Limace => limace(&mut v, dos, ventre, marque),
        Forme::Coquille => {
            for (y, c, a) in [(0.05, dos, 0.0), (0.1, ventre, 10.0)] {
                r(&mut v, [0.0, y, 0.0], [0.13, 0.02, 0.1], c, [a, 0.0, 0.0]);
                r(&mut v, [0.0, y + if a > 0.0 { 0.025 } else { -0.022 }, 0.0], [0.09, 0.015, 0.07], ton(c, 0.85), [a, 0.0, 0.0]);
            }
            b(&mut v, [0.0, 0.075, 0.085], [0.1, 0.012, 0.012], marque);
        }
        Forme::Ver => {
            for n in 0..9 {
                let (t, x) = (n as f32 / 8.0, (n as f32 * 1.1).sin() * 0.035);
                let g = 0.016 + 0.006 * (t * std::f32::consts::PI).sin();
                b(&mut v, [x, 0.02, -0.16 + 0.32 * t], [g, g, 0.024], if n == 5 { marque } else if n % 2 == 0 { dos } else { ton(dos, 0.88) });
            }
        }
        Forme::MillePattes => {
            for n in 0..9 {
                let z = -0.16 + 0.036 * n as f32;
                b(&mut v, [0.0, 0.03, z], [0.026, 0.014, 0.016], if n % 2 == 0 { dos } else { ton(dos, 0.82) });
                pair_r(&mut v, [0.045, 0.018, z], [0.024, 0.004, 0.005], marque, [0.0, 0.0, -24.0]);
            }
            b(&mut v, [0.0, 0.032, 0.165], [0.024, 0.016, 0.018], ventre);
            pair_r(&mut v, [0.02, 0.045, 0.21], [0.004, 0.004, 0.035], marque, [0.0, 24.0, 0.0]);
        }
        Forme::Meduse => meduse(&mut v, dos, ventre, marque),
        Forme::Etoile => {
            for n in 0..5 {
                let a = n as f32 * std::f32::consts::TAU / 5.0;
                let (x, z) = (a.sin(), a.cos());
                r(&mut v, [x * 0.1, 0.035, z * 0.1], [0.04, 0.03, 0.08], dos, [0.0, a.to_degrees(), 0.0]);
                r(&mut v, [x * 0.21, 0.025, z * 0.21], [0.025, 0.02, 0.05], ton(dos, 0.88), [0.0, a.to_degrees(), 0.0]);
                r(&mut v, [x * 0.13, 0.067, z * 0.13], [0.01, 0.004, 0.09], ventre, [0.0, a.to_degrees(), 0.0]);
            }
            b(&mut v, [0.0, 0.045, 0.0], [0.055, 0.035, 0.055], dos);
        }
        Forme::Oursin => {
            b(&mut v, [0.0, 0.09, 0.0], [0.08, 0.06, 0.08], ventre);
            for n in 0..14 {
                let (a, h) = (n as f32 * 2.399, 0.25 + n as f32 / 14.0 * 0.75);
                let l = (1.0 - (h - 0.25) * (h - 0.25)).max(0.05).sqrt();
                r(&mut v, [a.sin() * 0.11 * l, 0.07 + 0.12 * h, a.cos() * 0.11 * l], [0.008, 0.07, 0.008], if n % 2 == 0 { dos } else { marque }, [a.cos() * 75.0 * l, 0.0, -a.sin() * 75.0 * l]);
            }
        }
    }
    if k != 1.0 {
        echelle(&mut v, k);
    }
    Some(v)
}

fn echelle(v: &mut [Raw], k: f32) {
    for p in v {
        (p.c, p.h, p.pivot) = (p.c * k, p.h * k, p.pivot * k);
    }
}

/// Passe un modele dans d'autres teintes : la plus grande piece prend celle du dos, les claires celle du ventre, les sombres
/// celle de la marque ; le noir et le blanc des yeux restent.
fn teindre(v: &mut [Raw], [dos, ventre, marque]: [Col; 3]) {
    let clair = |c: Col| c[0] as f32 * 0.3 + c[1] as f32 * 0.59 + c[2] as f32 * 0.11;
    let Some(base) = v.iter().max_by(|a, b| (a.h.x * a.h.y * a.h.z).total_cmp(&(b.h.x * b.h.y * b.h.z))).map(|p| clair(p.color).max(8.0)) else { return };
    for p in v {
        if p.color == WHITE || p.color == BLACK || p.h.max_element() < 0.016 {
            continue;
        }
        let f = clair(p.color) / base;
        p.color = if f > 1.22 { ton(ventre, (f / 1.5).clamp(0.85, 1.08)) } else if f < 0.62 { ton(marque, (f / 0.45).clamp(0.8, 1.2)) } else { ton(dos, f) };
    }
}

#[allow(clippy::too_many_arguments)]
fn oiseau(v: &mut Vec<Raw>, [dos, ventre, marque]: [Col; 3], bec: Bec, patte: f32, cou: f32, longue: f32, vole: bool, nuit: bool) {
    let jambe = 0.02 + 0.16 * patte;
    let y = jambe + 0.1;
    let corne = if matches!(bec, Bec::Plat | Bec::Enorme | Bec::Long) { [222, 150, 60] } else { [84, 74, 66] };
    b(v, [0.0, y, 0.0], [0.075, 0.075, 0.14], dos);
    b(v, [0.0, y - 0.035, 0.035], [0.066, 0.052, 0.115], ventre);
    // Le cou, puis la tete ; celle des chouettes est large.
    let haut = y + 0.1 + 0.2 * cou;
    if cou > 0.15 {
        r(v, [0.0, y + 0.06 + 0.1 * cou, 0.13], [0.03, 0.05 + 0.1 * cou, 0.032], if cou > 1.0 { dos } else { ventre }, [8.0, 0.0, 0.0]);
    }
    let (t, z) = if nuit && bec == Bec::Croc { (0.085, 0.11) } else { (0.058, 0.15) };
    b(v, [0.0, haut, z], [t, 0.055, t], dos);
    b(v, [0.0, haut + 0.045, z - 0.01], [t * 0.8, 0.018, t * 0.8], marque);
    b(v, [0.0, haut - 0.03, z + t * 0.55], [t * 0.75, 0.022, t * 0.5], ventre);
    let oeil = if nuit { [240, 180, 50] } else { [238, 232, 220] };
    if t > 0.08 {
        pair(v, [0.038, haut + 0.005, z + t], [0.024, 0.024, 0.004], oeil);
        pair(v, [0.038, haut + 0.005, z + t + 0.004], [0.012, 0.014, 0.004], BLACK);
    } else {
        pair(v, [t, haut + 0.01, z + 0.02], [0.003, 0.014, 0.014], BLACK);
        pair(v, [t + 0.002, haut + 0.016, z + 0.025], [0.003, 0.005, 0.005], WHITE);
    }
    let zb = z + t;
    match bec {
        Bec::Court => b(v, [0.0, haut - 0.004, zb + 0.016], [0.014, 0.012, 0.02], corne),
        Bec::Fin => b(v, [0.0, haut - 0.004, zb + 0.034], [0.01, 0.009, 0.038], corne),
        Bec::Long => b(v, [0.0, haut - 0.006, zb + 0.075], [0.011, 0.01, 0.08], corne),
        Bec::Croc => {
            b(v, [0.0, haut - 0.002, zb + 0.018], [0.017, 0.017, 0.022], [226, 178, 60]);
            b(v, [0.0, haut - 0.022, zb + 0.032], [0.011, 0.014, 0.01], [60, 54, 52]);
        }
        Bec::Plat => b(v, [0.0, haut - 0.014, zb + 0.04], [0.032, 0.01, 0.045], corne),
        Bec::Gros => b(v, [0.0, haut - 0.006, zb + 0.018], [0.022, 0.024, 0.024], corne),
        Bec::Enorme => {
            b(v, [0.0, haut - 0.002, zb + 0.07], [0.022, 0.03, 0.075], marque);
            b(v, [0.0, haut - 0.02, zb + 0.15], [0.018, 0.02, 0.016], corne);
        }
    }
    let l = 0.05 + 0.1 * longue;
    queue(v, [0.0, y + 0.015, -0.13 - l], [0.045, 0.01, l], ton(dos, 0.86), [y + 0.015, -0.13]);
    queue(v, [0.0, y + 0.012, -0.13 - 2.0 * l], [0.03, 0.01, 0.022], marque, [y + 0.015, -0.13]);
    if vole {
        let ep = [0.06, y + 0.05];
        aile(v, [0.16, y + 0.055, 0.0], [0.1, 0.01, 0.075], dos, [0.0, 0.0, 4.0], ep);
        aile(v, [0.31, y + 0.065, -0.015], [0.07, 0.009, 0.06], ton(dos, 0.86), [0.0, -8.0, 4.0], ep);
        aile(v, [0.41, y + 0.07, -0.035], [0.05, 0.008, 0.04], marque, [0.0, -16.0, 4.0], ep);
        pair(v, [0.03, y - 0.09, -0.03], [0.008, 0.03, 0.008], corne);
    } else {
        // Les ailes repliees, et des pattes qui marchent.
        pair(v, [0.079, y + 0.015, -0.03], [0.008, 0.05, 0.12], ton(dos, 0.86));
        pair(v, [0.082, y - 0.005, -0.1], [0.007, 0.025, 0.05], marque);
        legs(v, [0.035, jambe / 2.0 + 0.01, 0.0], [0.009, jambe / 2.0, 0.009], corne, 1);
        feet(v, [0.035, 0.008, 0.02], [if bec == Bec::Plat { 0.034 } else { 0.018 }, 0.007, 0.034], corne, 1, jambe + 0.01);
    }
}

fn petit(v: &mut Vec<Raw>, [dos, ventre, marque]: [Col; 3], oreille: f32, longue: f32, touffe: bool, museau: f32) {
    b(v, [0.0, 0.17, -0.02], [0.095, 0.085, 0.17], dos);
    b(v, [0.0, 0.1, -0.01], [0.082, 0.022, 0.15], ventre);
    b(v, [0.0, 0.2, 0.2], [0.07, 0.065, 0.075], dos);
    let m = 0.025 + 0.04 * museau;
    b(v, [0.0, 0.175, 0.27 + m], [0.036, 0.034, m], ventre);
    b(v, [0.0, 0.188, 0.272 + 2.0 * m], [0.014, 0.012, 0.007], [60, 44, 46]);
    pair(v, [0.071, 0.215, 0.23], [0.003, 0.016, 0.016], BLACK);
    pair(v, [0.073, 0.222, 0.236], [0.003, 0.006, 0.006], WHITE);
    if oreille > 0.05 {
        let h = 0.012 + 0.075 * oreille;
        pair_r(v, [0.045, 0.25 + h * 0.85, 0.17], [0.024, h, 0.01], dos, [-10.0, 0.0, -14.0]);
        pair_r(v, [0.046, 0.25 + h * 0.85, 0.181], [0.014, h * 0.75, 0.003], [222, 164, 156], [-10.0, 0.0, -14.0]);
    }
    if touffe {
        let l = 0.03 + 0.09 * longue;
        queue(v, [0.0, 0.2, -0.18 - l], [0.045, 0.045, l], dos, [0.18, -0.18]);
        queue(v, [0.0, 0.215, -0.18 - 2.0 * l], [0.038, 0.038, 0.03], marque, [0.18, -0.18]);
    } else if longue > 0.05 {
        let l = 0.13 * longue;
        queue(v, [0.0, 0.14, -0.18 - l], [0.013, 0.013, l], [196, 150, 140], [0.14, -0.18]);
    }
    for (z, phase) in [(0.09, 1), (-0.12, -1)] {
        legs(v, [0.06, 0.05, z], [0.024, 0.045, 0.03], ton(dos, 0.85), phase);
        feet(v, [0.06, 0.01, z + 0.02], [0.022, 0.01, 0.034], marque, phase, 0.095);
    }
}

fn chauve_souris(v: &mut Vec<Raw>, dos: Col, marque: Col) {
    b(v, [0.0, 0.16, 0.0], [0.05, 0.05, 0.09], dos);
    b(v, [0.0, 0.18, 0.11], [0.045, 0.042, 0.04], dos);
    pair_r(v, [0.032, 0.25, 0.1], [0.018, 0.035, 0.008], marque, [0.0, 0.0, -12.0]);
    pair(v, [0.022, 0.19, 0.151], [0.007, 0.007, 0.003], BLACK);
    b(v, [0.0, 0.168, 0.155], [0.012, 0.009, 0.007], marque);
    let ep = [0.045, 0.18];
    aile(v, [0.14, 0.185, 0.0], [0.095, 0.006, 0.08], marque, [0.0, 0.0, 4.0], ep);
    aile(v, [0.3, 0.195, -0.01], [0.075, 0.005, 0.065], ton(marque, 1.15), [0.0, -10.0, 4.0], ep);
    aile(v, [0.2, 0.192, 0.075], [0.16, 0.008, 0.008], dos, [0.0, 0.0, 4.0], ep);
}

fn lezard(v: &mut Vec<Raw>, dos: Col, ventre: Col, marque: Col, lisse: bool) {
    let w = if lisse { 0.05 } else { 0.058 };
    b(v, [0.0, 0.07, 0.0], [w, 0.036, 0.15], dos);
    b(v, [0.0, 0.042, 0.0], [w * 0.85, 0.012, 0.14], ventre);
    b(v, [0.0, 0.08, 0.2], [w * 0.9, 0.034, 0.06], dos);
    if lisse {
        for (x, z) in [(0.025, 0.09), (-0.02, 0.03), (0.024, -0.04), (-0.025, -0.1), (0.0, 0.19)] {
            b(v, [x, 0.107, z], [0.016, 0.003, 0.02], marque);
        }
    } else {
        b(v, [0.0, 0.107, 0.0], [0.012, 0.004, 0.14], marque);
        pair(v, [w + 0.001, 0.075, 0.0], [0.003, 0.009, 0.13], marque);
    }
    pair(v, [w * 0.9, 0.095, 0.225], [0.004, 0.011, 0.011], BLACK);
    for (k, (h, l)) in [(0.03, 0.06), (0.021, 0.07), (0.012, 0.07)].into_iter().enumerate() {
        queue(v, [0.0, 0.065 - 0.008 * k as f32, -0.2 - 0.13 * k as f32], [h, h, l], if k == 1 { ton(dos, 0.88) } else { dos }, [0.065, -0.14]);
    }
    for (z, phase) in [(0.1, 1), (-0.1, -1)] {
        pair(v, [w + 0.03, 0.055, z], [0.035, 0.012, 0.014], dos);
        legs(v, [w + 0.06, 0.028, z + 0.01], [0.012, 0.028, 0.018], ton(dos, 0.85), phase);
    }
}

fn serpent(v: &mut Vec<Raw>, dos: Col, ventre: Col, marque: Col) {
    // Il ondule : des anneaux de part et d'autre de la ligne.
    b(v, [0.0, 0.065, 0.36], [0.045, 0.028, 0.06], dos);
    b(v, [0.0, 0.05, 0.36], [0.04, 0.016, 0.056], ventre);
    pair(v, [0.046, 0.075, 0.385], [0.003, 0.009, 0.009], BLACK);
    b(v, [0.0, 0.052, 0.445], [0.004, 0.002, 0.028], [200, 50, 50]);
    for k in 0..9 {
        let (z, a) = (0.28 - 0.085 * k as f32, k as f32 * 0.85);
        let w = 0.036 * (1.0 - (k as f32 / 10.0).powi(3)) - 0.002 * k as f32 * 0.5;
        let c = if k % 2 == 0 { dos } else { ton(dos, 0.9) };
        let x = a.sin() * 0.07;
        if k == 0 {
            b(v, [x, 0.045, z], [w, w, 0.05], c);
        } else {
            queue(v, [x, 0.045, z], [w, w, 0.05], c, [0.045, 0.28]);
            queue(v, [x, 0.046 + w, z], [w * 0.55, 0.003, 0.024], marque, [0.045, 0.28]);
        }
    }
}

fn grenouille(v: &mut Vec<Raw>, dos: Col, ventre: Col, marque: Col) {
    r(v, [0.0, 0.11, 0.0], [0.075, 0.05, 0.1], dos, [-14.0, 0.0, 0.0]);
    b(v, [0.0, 0.075, 0.03], [0.066, 0.03, 0.08], ventre);
    b(v, [0.0, 0.135, 0.09], [0.068, 0.032, 0.05], dos);
    pair(v, [0.045, 0.178, 0.095], [0.02, 0.019, 0.02], ton(dos, 1.1));
    pair(v, [0.06, 0.182, 0.102], [0.007, 0.012, 0.012], BLACK);
    for (x, z) in [(0.03, -0.03), (-0.035, 0.01), (0.0, -0.07)] {
        r(v, [x, 0.155 + z * 0.2, z], [0.015, 0.006, 0.018], marque, [-14.0, 0.0, 0.0]);
    }
    legs(v, [0.095, 0.05, -0.05], [0.026, 0.045, 0.055], ton(dos, 0.86), 1);
    feet(v, [0.105, 0.008, 0.0], [0.026, 0.008, 0.05], marque, 1, 0.09);
    legs(v, [0.07, 0.04, 0.085], [0.014, 0.038, 0.016], ton(dos, 0.86), -1);
    feet(v, [0.075, 0.007, 0.1], [0.02, 0.007, 0.022], marque, -1, 0.08);
}

fn requin(v: &mut Vec<Raw>, dos: Col, ventre: Col) {
    b(v, [0.0, 0.34, 0.0], [0.19, 0.19, 0.6], dos);
    b(v, [0.0, 0.2, 0.05], [0.165, 0.06, 0.52], ventre);
    b(v, [0.0, 0.36, 0.72], [0.14, 0.12, 0.15], dos);
    b(v, [0.0, 0.24, 0.7], [0.11, 0.02, 0.12], ventre);
    pair(v, [0.142, 0.38, 0.76], [0.004, 0.024, 0.024], BLACK);
    for z in [0.46, 0.5, 0.54] {
        pair(v, [0.191, 0.34, z], [0.003, 0.07, 0.008], ton(dos, 0.6));
    }
    r(v, [0.0, 0.62, 0.05], [0.02, 0.14, 0.11], dos, [-24.0, 0.0, 0.0]);
    pair_r(v, [0.32, 0.25, 0.2], [0.18, 0.018, 0.1], dos, [0.0, 22.0, -16.0]);
    queue(v, [0.0, 0.35, -0.78], [0.1, 0.11, 0.2], dos, [0.35, -0.6]);
    queue(v, [0.0, 0.52, -1.04], [0.02, 0.2, 0.08], dos, [0.35, -0.6]);
    queue(v, [0.0, 0.24, -1.0], [0.02, 0.09, 0.05], ton(dos, 0.88), [0.35, -0.6]);
}

fn raie(v: &mut Vec<Raw>, dos: Col, ventre: Col, marque: Col) {
    b(v, [0.0, 0.1, 0.0], [0.13, 0.045, 0.22], dos);
    b(v, [0.0, 0.05, 0.0], [0.12, 0.012, 0.2], ventre);
    let ep = [0.12, 0.1];
    aile(v, [0.23, 0.095, 0.02], [0.12, 0.022, 0.18], dos, [0.0, 0.0, 0.0], ep);
    aile(v, [0.39, 0.095, 0.0], [0.06, 0.014, 0.1], ton(dos, 0.9), [0.0, 0.0, 0.0], ep);
    pair(v, [0.055, 0.155, 0.13], [0.02, 0.02, 0.024], dos);
    pair(v, [0.074, 0.158, 0.135], [0.004, 0.011, 0.011], BLACK);
    for (x, z) in [(0.06, -0.02), (-0.05, 0.05), (-0.07, -0.1), (0.02, -0.12)] {
        b(v, [x, 0.146, z], [0.018, 0.003, 0.018], marque);
    }
    for k in 0..3 {
        let e = 0.022 - 0.006 * k as f32;
        queue(v, [0.0, 0.1, -0.3 - 0.16 * k as f32], [e, e, 0.085], dos, [0.1, -0.22]);
    }
}

fn papillon(v: &mut Vec<Raw>, dos: Col, ventre: Col, marque: Col) {
    b(v, [0.0, 0.1, 0.0], [0.014, 0.014, 0.075], marque);
    b(v, [0.0, 0.106, 0.08], [0.016, 0.016, 0.016], marque);
    pair_r(v, [0.018, 0.14, 0.115], [0.003, 0.003, 0.035], marque, [-32.0, 14.0, 0.0]);
    let ep = [0.012, 0.106];
    aile(v, [0.09, 0.108, 0.045], [0.08, 0.004, 0.055], dos, [0.0, -14.0, 0.0], ep);
    aile(v, [0.165, 0.11, 0.06], [0.022, 0.005, 0.052], marque, [0.0, -14.0, 0.0], ep);
    aile(v, [0.1, 0.113, 0.05], [0.028, 0.003, 0.02], ventre, [0.0, -14.0, 0.0], ep);
    aile(v, [0.075, 0.104, -0.05], [0.062, 0.004, 0.045], ton(dos, 0.92), [0.0, 18.0, 0.0], ep);
    aile(v, [0.085, 0.109, -0.055], [0.02, 0.003, 0.018], ventre, [0.0, 18.0, 0.0], ep);
    aile(v, [0.11, 0.105, -0.085], [0.035, 0.005, 0.012], marque, [0.0, 18.0, 0.0], ep);
}

fn libellule(v: &mut Vec<Raw>, dos: Col, ventre: Col, verre: Col) {
    b(v, [0.0, 0.1, 0.03], [0.02, 0.022, 0.035], dos);
    b(v, [0.0, 0.105, 0.085], [0.028, 0.02, 0.02], ventre);
    pair(v, [0.02, 0.112, 0.09], [0.014, 0.014, 0.014], ton(dos, 0.55));
    for k in 0..4 {
        b(v, [0.0, 0.102, -0.03 - 0.055 * k as f32], [0.009, 0.009, 0.028], if k % 2 == 0 { dos } else { ton(dos, 0.72) });
    }
    let ep = [0.015, 0.122];
    aile(v, [0.12, 0.124, 0.045], [0.105, 0.003, 0.02], verre, [0.0, -6.0, 0.0], ep);
    aile(v, [0.115, 0.124, -0.005], [0.1, 0.003, 0.024], ton(verre, 0.93), [0.0, 8.0, 0.0], ep);
    aile(v, [0.2, 0.128, 0.053], [0.012, 0.003, 0.008], ton(dos, 0.5), [0.0, -6.0, 0.0], ep);
}

fn mouche(v: &mut Vec<Raw>, dos: Col, ventre: Col, marque: Col) {
    b(v, [0.0, 0.1, 0.035], [0.036, 0.036, 0.036], dos);
    b(v, [0.0, 0.1, 0.09], [0.028, 0.028, 0.02], marque);
    pair(v, [0.024, 0.108, 0.1], [0.01, 0.015, 0.014], BLACK);
    for (k, c) in [ventre, marque, ventre, marque].into_iter().enumerate() {
        let w = 0.038 - 0.006 * k as f32;
        b(v, [0.0, 0.096, -0.015 - 0.026 * k as f32], [w, w, 0.013], c);
    }
    let ep = [0.02, 0.135];
    aile(v, [0.08, 0.138, -0.005], [0.06, 0.003, 0.03], [222, 230, 234], [0.0, 24.0, 6.0], ep);
    for z in [0.055, 0.03, 0.005] {
        pair_r(v, [0.036, 0.052, z], [0.004, 0.026, 0.004], marque, [0.0, 0.0, 22.0]);
    }
}

fn six_pattes(v: &mut Vec<Raw>, l: f32, h: f32, c: Col) {
    for (k, z) in [0.05f32, 0.0, -0.05].into_iter().enumerate() {
        pair_r(v, [l, h, z], [0.03, 0.005, 0.005], c, [0.0, 0.0, 16.0]);
        legs(v, [l + 0.028, h * 0.5, z * 1.3], [0.005, h * 0.5, 0.005], c, if k % 2 == 0 { 1 } else { -1 });
    }
}

fn coleoptere(v: &mut Vec<Raw>, dos: Col, ventre: Col, marque: Col) {
    pair(v, [0.032, 0.07, -0.025], [0.031, 0.036, 0.07], dos);
    b(v, [0.0, 0.108, -0.025], [0.003, 0.002, 0.07], ventre);
    pair(v, [0.03, 0.107, -0.005], [0.012, 0.002, 0.013], ventre);
    pair(v, [0.036, 0.107, -0.055], [0.011, 0.002, 0.012], ventre);
    b(v, [0.0, 0.065, 0.068], [0.048, 0.03, 0.022], marque);
    b(v, [0.0, 0.058, 0.102], [0.028, 0.02, 0.016], ton(marque, 0.85));
    pair(v, [0.027, 0.066, 0.108], [0.006, 0.007, 0.007], WHITE);
    pair_r(v, [0.03, 0.08, 0.135], [0.003, 0.003, 0.028], marque, [-20.0, 26.0, 0.0]);
    six_pattes(v, 0.068, 0.04, ton(marque, 0.9));
}

fn fourmi(v: &mut Vec<Raw>, dos: Col, marque: Col) {
    b(v, [0.0, 0.065, -0.07], [0.034, 0.032, 0.045], dos);
    b(v, [0.0, 0.055, 0.0], [0.015, 0.016, 0.034], marque);
    b(v, [0.0, 0.065, 0.06], [0.026, 0.024, 0.026], dos);
    pair(v, [0.026, 0.07, 0.068], [0.003, 0.006, 0.006], BLACK);
    pair_r(v, [0.022, 0.09, 0.1], [0.003, 0.003, 0.028], marque, [-26.0, 24.0, 0.0]);
    pair(v, [0.01, 0.052, 0.092], [0.005, 0.005, 0.01], marque);
    six_pattes(v, 0.036, 0.045, marque);
}

fn criquet(v: &mut Vec<Raw>, dos: Col, ventre: Col, marque: Col) {
    b(v, [0.0, 0.085, -0.02], [0.026, 0.028, 0.1], ventre);
    b(v, [0.0, 0.106, -0.045], [0.029, 0.018, 0.11], dos);
    b(v, [0.0, 0.1, 0.075], [0.03, 0.034, 0.03], dos);
    b(v, [0.0, 0.1, 0.12], [0.024, 0.032, 0.018], ton(dos, 1.08));
    pair(v, [0.024, 0.115, 0.124], [0.005, 0.01, 0.009], BLACK);
    pair_r(v, [0.012, 0.15, 0.16], [0.003, 0.003, 0.05], marque, [-34.0, 14.0, 0.0]);
    // Les grandes pattes de derriere, pliees.
    pair_r(v, [0.042, 0.12, -0.05], [0.01, 0.014, 0.07], dos, [32.0, 0.0, 0.0]);
    pair_r(v, [0.044, 0.075, -0.115], [0.005, 0.07, 0.006], marque, [20.0, 0.0, 0.0]);
    for z in [0.08, 0.035] {
        legs(v, [0.034, 0.035, z], [0.005, 0.035, 0.005], marque, if z > 0.05 { 1 } else { -1 });
    }
}

fn araignee(v: &mut Vec<Raw>, dos: Col, ventre: Col, marque: Col) {
    b(v, [0.0, 0.085, -0.075], [0.052, 0.045, 0.06], dos);
    b(v, [0.0, 0.132, -0.08], [0.022, 0.003, 0.04], ventre);
    b(v, [0.0, 0.133, -0.08], [0.008, 0.004, 0.028], marque);
    b(v, [0.0, 0.075, 0.02], [0.036, 0.028, 0.036], ton(dos, 0.85));
    for (x, y) in [(0.01, 0.092), (0.026, 0.085)] {
        pair(v, [x, y, 0.057], [0.006, 0.006, 0.003], BLACK);
    }
    pair(v, [0.012, 0.055, 0.06], [0.007, 0.013, 0.007], marque);
    for (k, (z, ry)) in [(0.045f32, -38.0), (0.022, -12.0), (-0.002, 14.0), (-0.024, 38.0)].into_iter().enumerate() {
        pair_r(v, [0.075, 0.105, z * 1.7], [0.05, 0.007, 0.007], dos, [0.0, ry, 28.0]);
        legs(v, [0.125, 0.06, z * 2.9], [0.006, 0.06, 0.006], ton(dos, 0.72), if k % 2 == 0 { 1 } else { -1 });
    }
}

fn scorpion(v: &mut Vec<Raw>, dos: Col, marque: Col) {
    b(v, [0.0, 0.05, 0.0], [0.042, 0.026, 0.085], dos);
    for z in [-0.04, 0.0, 0.04] {
        b(v, [0.0, 0.077, z], [0.036, 0.003, 0.012], marque);
    }
    pair(v, [0.012, 0.077, 0.07], [0.006, 0.005, 0.005], BLACK);
    // La queue se recourbe au-dessus du dos.
    for (y, z, a) in [(0.06, -0.105, 0.0), (0.1, -0.135, 55.0), (0.15, -0.13, 100.0), (0.185, -0.095, 145.0)] {
        r(v, [0.0, y, z], [0.017, 0.016, 0.028], dos, [a, 0.0, 0.0]);
    }
    r(v, [0.0, 0.178, -0.055], [0.008, 0.008, 0.02], marque, [28.0, 0.0, 0.0]);
    pair_r(v, [0.07, 0.05, 0.1], [0.012, 0.012, 0.045], dos, [0.0, 40.0, 0.0]);
    pair(v, [0.09, 0.05, 0.165], [0.026, 0.02, 0.03], marque);
    pair(v, [0.078, 0.05, 0.21], [0.007, 0.012, 0.022], marque);
    pair(v, [0.104, 0.05, 0.205], [0.007, 0.012, 0.018], marque);
    six_pattes(v, 0.05, 0.036, dos);
}

fn crabe(v: &mut Vec<Raw>, dos: Col, ventre: Col, marque: Col) {
    b(v, [0.0, 0.1, 0.0], [0.125, 0.036, 0.085], dos);
    b(v, [0.0, 0.14, 0.0], [0.085, 0.01, 0.06], ton(dos, 1.12));
    b(v, [0.0, 0.066, 0.0], [0.1, 0.01, 0.07], ventre);
    pair(v, [0.03, 0.15, 0.085], [0.008, 0.02, 0.008], dos);
    pair(v, [0.03, 0.176, 0.085], [0.011, 0.011, 0.011], BLACK);
    pair_r(v, [0.14, 0.095, 0.105], [0.018, 0.018, 0.05], dos, [0.0, 32.0, 0.0]);
    pair(v, [0.14, 0.1, 0.18], [0.034, 0.028, 0.034], marque);
    pair(v, [0.122, 0.1, 0.23], [0.01, 0.02, 0.022], marque);
    pair(v, [0.158, 0.1, 0.225], [0.008, 0.014, 0.018], ventre);
    for (k, z) in [0.04f32, 0.0, -0.045].into_iter().enumerate() {
        pair_r(v, [0.155, 0.095, z], [0.045, 0.011, 0.012], dos, [0.0, 0.0, 14.0]);
        legs(v, [0.198, 0.045, z * 1.2], [0.009, 0.045, 0.01], marque, if k % 2 == 0 { 1 } else { -1 });
    }
}

fn limace(v: &mut Vec<Raw>, dos: Col, ventre: Col, marque: Col) {
    b(v, [0.0, 0.05, 0.0], [0.035, 0.035, 0.12], dos);
    b(v, [0.0, 0.015, 0.0], [0.045, 0.014, 0.15], ventre);
    b(v, [0.0, 0.045, -0.14], [0.02, 0.02, 0.03], dos);
    b(v, [0.0, 0.088, 0.03], [0.028, 0.006, 0.05], marque);
    b(v, [0.0, 0.05, 0.135], [0.028, 0.028, 0.02], ton(dos, 1.08));
    pair_r(v, [0.014, 0.095, 0.145], [0.005, 0.03, 0.005], dos, [14.0, 0.0, -10.0]);
    pair(v, [0.019, 0.128, 0.153], [0.007, 0.007, 0.007], BLACK);
}

fn escargot(v: &mut Vec<Raw>, dos: Col, ventre: Col, marque: Col) {
    b(v, [0.0, 0.022, 0.01], [0.038, 0.02, 0.14], ventre);
    b(v, [0.0, 0.055, 0.125], [0.026, 0.03, 0.024], ventre);
    pair_r(v, [0.014, 0.105, 0.135], [0.005, 0.03, 0.005], ventre, [12.0, 0.0, -10.0]);
    pair(v, [0.019, 0.137, 0.142], [0.007, 0.007, 0.007], BLACK);
    // La coquille : trois tours, de plus en plus petits.
    b(v, [0.0, 0.115, -0.02], [0.052, 0.075, 0.075], dos);
    pair(v, [0.054, 0.115, -0.02], [0.012, 0.052, 0.052], marque);
    pair(v, [0.066, 0.115, -0.02], [0.008, 0.03, 0.03], dos);
    b(v, [0.0, 0.192, -0.02], [0.04, 0.004, 0.05], marque);
}

fn meduse(v: &mut Vec<Raw>, dos: Col, ventre: Col, marque: Col) {
    b(v, [0.0, 0.42, 0.0], [0.17, 0.05, 0.17], dos);
    b(v, [0.0, 0.485, 0.0], [0.12, 0.02, 0.12], ventre);
    b(v, [0.0, 0.365, 0.0], [0.185, 0.014, 0.185], ventre);
    for (x, z) in [(0.05, 0.05), (-0.05, -0.05), (0.05, -0.05), (-0.05, 0.05)] {
        b(v, [x, 0.507, z], [0.022, 0.004, 0.022], marque);
        for (k, y) in [0.28f32, 0.16, 0.06].into_iter().enumerate() {
            queue(v, [x * 1.3, y, z * 1.3], [0.018 - 0.004 * k as f32, 0.062, 0.006], if k % 2 == 0 { marque } else { ventre }, [0.35, 0.0]);
        }
    }
    for k in 0..8 {
        let a = k as f32 * std::f32::consts::TAU / 8.0;
        queue(v, [a.sin() * 0.16, 0.24, a.cos() * 0.16], [0.004, 0.11, 0.004], ventre, [0.35, 0.0]);
    }
}

/// Combien de fois par seconde ses ailes battent, et de combien.
pub fn battement(e: shared::mobs::Espece) -> Option<(f32, f32)> {
    let s = shared::planete::especes::de(e)?;
    Some(match s.famille.forme {
        Forme::Papillon => (3.2, 1.0),
        Forme::Libellule => (18.0, 0.4),
        Forme::Mouche => (24.0, 0.6),
        Forme::ChauveSouris => (6.0, 0.8),
        Forme::Raie => (0.6, 0.35),
        // Les petits battent plus vite.
        Forme::Oiseau { .. } => ((5.5 / s.famille.taille).clamp(2.0, 9.0), 0.7),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::planete::{especes, vivant};

    /// Chaque forme a son modele, a peu pres dans sa boite.
    #[test]
    fn chaque_corps_se_dessine() {
        let a = vivant::atlas();
        let mut vues = std::collections::HashSet::new();
        for r in (0..a.combien() as u32).step_by(37) {
            let Some(s) = especes::de(especes::numero(r)) else { continue };
            if !vues.insert(format!("{:?}", s.famille.forme)) {
                continue;
            }
            let v = brut(s).unwrap_or_else(|| panic!("{:?} n'a pas de modele", s.famille.forme));
            let haut = v.iter().map(|p| p.c.y + p.h.y).fold(0.0, f32::max);
            assert!(!v.is_empty() && haut < s.bete.taille.1 as f32 * 2.2 + 0.3, "{:?} : {haut} pour {}", s.famille.forme, s.bete.taille.1);
        }
        assert!(vues.len() > 60, "{}", vues.len());
    }

    /// Une planche a regarder : EPICUBE_PLANCHE=/chemin cargo test ... -- --ignored planche_des_especes.
    #[test]
    #[ignore]
    fn planche_des_especes() {
        let Ok(ou) = std::env::var("EPICUBE_PLANCHE") else { return };
        const NOMS: &str = "Erithacus rubecula|Cyanistes caeruleus|Turdus merula|Corvus corax|Pica pica|Alcedo atthis|Upupa epops|Ardea cinerea|Ciconia ciconia|Anas platyrhynchos|Cygnus olor|Phasianus colchicus|Tyto alba|Falco peregrinus|Chroicocephalus ridibundus|Ramphastos toco|Psittacula krameri|Phoenicopterus roseus|Vanellus vanellus|Dendrocopos major|Sciurus vulgaris|Rattus norvegicus|Oryctolagus cuniculus|Talpa europaea|Vulpes vulpes|Mustela erminea|Pipistrellus pipistrellus|Podarcis muralis|Natrix natrix|Trachemys scripta|Bufo bufo|Salamandra salamandra|Salmo trutta|Amphiprion ocellaris|Zanclus cornutus|Esox lucius|Raja clavata|Prionace glauca|Aglais io|Papilio machaon|Libellula depressa|Apis mellifera|Coccinella septempunctata|Lucanus cervus|Tettigonia viridissima|Formica rufa|Araneus diadematus|Buthus occitanus|Cancer pagurus|Palaemon serratus|Cornu aspersum|Arion vulgaris|Mytilus edulis|Aurelia aurita|Asterias rubens|Paracentrotus lividus|Octopus vulgaris|Cervus nippon|Panthera pardus|Bubo bubo|Lumbricus terrestris|Holothuria forskali|Lithobius forficatus|Scolopendra cingulata|Holothuria tubulosa";
        const T: usize = 150;
        let (cols, noms) = (10, NOMS.split('|').collect::<Vec<_>>());
        let (w, h) = (cols * T, noms.len().div_ceil(cols) * T);
        let mut px = vec![150u8; w * h * 3];
        for (n, nom) in noms.iter().enumerate() {
            let Some(e) = especes::du_nom(nom) else {
                println!("absente : {nom}");
                continue;
            };
            let boites = brut(especes::de(e).unwrap()).unwrap();
            let (x0, y0) = (n % cols * T, n / cols * T);
            for (c, t) in crate::encyclopedie::faces(&boites, 0.75, (T as f32, T as f32)) {
                for y in 0..T {
                    for x in 0..T {
                        let p = [x as f32 + 0.5, y as f32 + 0.5];
                        let cote = |k: usize| (c[(k + 1) % 4][0] - c[k][0]) * (p[1] - c[k][1]) - (c[(k + 1) % 4][1] - c[k][1]) * (p[0] - c[k][0]);
                        let s = [cote(0), cote(1), cote(2), cote(3)];
                        if s.iter().all(|v| *v >= 0.0) || s.iter().all(|v| *v <= 0.0) {
                            let o = ((y0 + y) * w + x0 + x) * 3;
                            (0..3).for_each(|k| px[o + k] = (t[k].powf(1.0 / 2.2) * 255.0).min(255.0) as u8);
                        }
                    }
                }
            }
        }
        std::fs::write(ou, [format!("P6 {w} {h} 255\n").into_bytes(), px].concat()).unwrap();
    }
}
