//! Les dessins de tous les mineraux de la Terre, des 118 elements, des roches a cristaux et du laboratoire. Des milliers
//! d'images : chacune se dessine a la demande, d'apres ce qu'est la chose. Un mineral montre la forme de son systeme
//! cristallin et sa couleur ; un element, sa case du tableau periodique.
use crate::pixel_usa::N;
use crate::pixels::art::{self, noise, rnd};
use crate::pixels::natif::Art;
use crate::pixels::objets::{pxh, shape, G, P};
use shared::apport::*;
use shared::blocks::Tile;
use shared::planete::{elements, mineraux};

pub fn art(tile: Tile) -> Option<Art> {
    if let Some(e) = tile.checked_sub(T_MINERAUX) {
        return mineraux::tous().get(e as usize).map(|m| mineral(m, e));
    }
    elements::tous().get(tile.checked_sub(T_ELEMENTS)? as usize).map(element)
}

/// La couleur d'une famille du tableau.
pub fn famille(f: &str) -> u32 {
    match f {
        "métal alcalin" => 0xC8503C,
        "métal alcalino-terreux" => 0xD08A34,
        "métal de transition" => 0x4A7EB4,
        "métal pauvre" => 0x5E8E8A,
        "métalloïde" => 0x7E9A3E,
        "non-métal" => 0x3E9A5A,
        "halogène" => 0x2E9AA0,
        "gaz noble" => 0x7A5AB4,
        "lanthanide" => 0xB45A8E,
        _ => 0x9A4A62,
    }
}

/// La case d'un element : la couleur de sa famille, son symbole.
fn element(e: &elements::Element) -> Art {
    let fond = famille(e.famille);
    let mut t = vec![0u32; N * N];
    for y in 1..31usize {
        for x in 1..31usize {
            let bord = x.min(y).min(31 - x).min(31 - y);
            t[y * N + x] = match bord {
                1 => art::shade(fond, 0.45),
                2 if x < 31 - x.max(y) + 2 || y == 2 || x == 2 => art::shade(fond, 1.3),
                2 => art::shade(fond, 0.7),
                _ => fond,
            };
        }
    }
    let formes: Vec<_> = e.symbole.chars().filter_map(crate::font::shape).collect();
    let large = formes.iter().map(|f| crate::font::width(f) + 1).sum::<usize>() * 2 - 2;
    let mut x0 = (32 - large) / 2;
    for f in &formes {
        for (j, r) in f.rows.iter().enumerate() {
            for (i, _) in r.chars().enumerate().filter(|c| c.1 == '#') {
                for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let (x, y) = (x0 + i * 2 + a, 9 + j * 2 + b);
                    t[(y + 1) * N + x + 1] = art::shade(fond, 0.35);
                }
            }
        }
        for (j, r) in f.rows.iter().enumerate() {
            for (i, _) in r.chars().enumerate().filter(|c| c.1 == '#') {
                for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    t[(9 + j * 2 + b) * N + x0 + i * 2 + a] = 0xFFFFFF;
                }
            }
        }
        x0 += (crate::font::width(f) + 1) * 2;
    }
    // Sa vraie couleur, en un liseré sous le symbole.
    for x in 6..26 {
        t[26 * N + x] = e.couleur;
        t[27 * N + x] = art::shade(e.couleur, 0.75);
    }
    plat(&t)
}

fn plat(t: &[u32]) -> Art {
    shape(N, 1, false, |x, y| {
        let c = t[y as usize * N + x as usize];
        if c == 0 { None } else { pxh(c & 0xFF_FFFF, G::Flat, 0.5, 0.2) }
    })
}

/// Un cristal pose sur la gangue : son pied, sa taille, son penchant.
struct Cristal {
    x: f32,
    pied: f32,
    large: f32,
    haut: f32,
    penche: f32,
}

/// Le ton d'un point d'un cristal (0 : dehors ; 1 le trait, 2 l'ombre, 3 le corps, 4 la lumiere, 5 l'eclat).
fn ton(s: u8, c: &Cristal, x: f32, y: f32) -> u8 {
    let h = (c.pied - y) / c.haut;
    if !(0.0..=1.0).contains(&h) {
        return 0;
    }
    // Ou l'on est en travers, de -1 a 1, et la largeur qu'a le cristal a cette hauteur.
    let u = (x - c.x - c.penche * (c.pied - y)) / (c.large / 2.0);
    let l = match s {
        // Une lame biseautee ; une table ; une pointe ; un coin tordu.
        1 => if h > 0.8 { (1.0 - (h - 0.8) * 3.4 * ((u + 1.0) / 2.0)).max(0.0) } else { 1.0 },
        2 => if h > 0.9 { 0.8 } else { 1.0 },
        3 => if h > 0.55 { (1.0 - h) / 0.45 } else { 1.0 },
        4 => if h > 0.6 { 1.0 - (h - 0.6) * 1.6 } else { 0.8 + h * 0.33 },
        6 => if h > 0.86 { 1.0 - (h - 0.86) * 2.6 } else { 1.0 },
        7 => if h > 0.72 { (1.0 - h) / 0.28 } else { 1.0 },
        // Un rognon.
        _ => (1.0 - (h * 2.0 - 0.7).max(0.0).powi(2) / 1.69).max(0.0).sqrt(),
    };
    if u.abs() > l || l <= 0.0 {
        return 0;
    }
    let bord = (l - u.abs()) * c.large / 2.0;
    if bord < 1.0 || (1.0 - h) * c.haut < 1.0 {
        return 1;
    }
    match s {
        0 => if (u + 0.35).powi(2) + (h - 0.62).powi(2) < 0.03 { 5 } else if u < -0.2 && h > 0.35 { 4 } else if u > 0.45 || h < 0.2 { 2 } else { 3 },
        2 => if h > 0.82 { 5 } else if u < 0.1 { 4 } else { 3 },
        _ => {
            let arete = [0.0, -0.15, 0.0, -0.3, 0.1, 0.0, -0.34, 0.0][s as usize];
            if (u - arete).abs() * c.large < 1.1 { 5 } else if u < arete { 4 } else if s == 6 && u > 0.4 || s != 6 && u > 0.55 { 2 } else { 3 }
        }
    }
}

/// Un cube vu d'en haut : trois faces.
fn cube(x: f32, y: f32, cx: f32, bas: f32, r: f32) -> u8 {
    let (dx, dy) = ((x - cx).abs(), bas - y);
    let t = r * 0.5;
    let (sol, toit) = (dx * 0.5, r + t * 2.0 - dx * 0.5);
    if dx > r || dy < sol || dy > toit {
        return 0;
    }
    let arete = r + dx * 0.5;
    if r - dx < 1.0 || dy - sol < 1.0 || toit - dy < 1.0 {
        1
    } else if (dy - arete).abs() < 0.9 || dx < 0.6 && dy < arete {
        5
    } else if dy > arete {
        4
    } else if x < cx {
        3
    } else {
        2
    }
}

/// Les cristaux d'un mineral sur leur morceau de roche.
fn mineral(m: &mineraux::Mineral, rang: u32) -> Art {
    let r = |k: i32| rnd(rang as i32, k, 77);
    let c = m.couleur;
    let metal = matches!(m.classe, "sulfure" | "sulfosel" | "élément natif");
    let gamme = [0, art::shade(c, 0.36), art::shade(c, 0.66), c, art::shade(c, 1.22), if metal { art::shade(c, 1.6) } else { art::shade(c, 1.45) }];
    // Une tache d'une autre teinte, propre a lui : deux mineraux voisins ne se confondent pas.
    let teinte = art::shade(c, 0.8 + 0.1 * (rang % 4) as f32);
    let combien = 2 + (r(0) * 3.0) as usize;
    let mut l: Vec<Cristal> = (0..combien)
        .map(|k| {
            let i = k as i32;
            let place = 6.0 + 20.0 * (k as f32 + 0.5) / combien as f32 + (r(i + 10) - 0.5) * 3.0;
            let milieu = 1.0 - ((place - 16.0) / 13.0).abs();
            let (large, haut) = match m.systeme {
                1 => (5.0 + 3.0 * r(i + 20), 12.0 + 11.0 * milieu),
                2 => (9.0 + 3.0 * r(i + 20), 7.0 + 9.0 * milieu),
                3 => (6.0 + 3.0 * r(i + 20), 11.0 + 13.0 * milieu),
                4 => (9.0 + 3.0 * r(i + 20), 8.0 + 8.0 * milieu),
                6 => (8.0 + 2.0 * r(i + 20), 10.0 + 11.0 * milieu),
                7 => (7.0 + 2.0 * r(i + 20), 10.0 + 11.0 * milieu),
                _ => (11.0 + 3.0 * r(i + 20), 9.0 + 6.0 * milieu),
            };
            let penche = (place - 16.0) / 16.0 * [0.3, 0.7, 0.15, 0.6, 0.9, 0.0, 0.4, 0.3][m.systeme as usize];
            Cristal { x: place, pied: 26.0 + 1.5 * milieu, large, haut: haut * (0.85 + 0.25 * r(i + 30)), penche }
        })
        .collect();
    // Les plus grands derriere.
    l.sort_by(|a, b| b.haut.total_cmp(&a.haut));
    let gros = 5.0 + 1.5 * r(1);
    let cubes = [(11.0 + 2.0 * r(2), 25.0, gros), (21.5 - 2.0 * r(3), 26.5, 9.5 - gros + 1.5), (16.0 + 3.0 * (r(4) - 0.5), 14.0 + 2.0 * r(5), 4.0 + r(6))];
    let point = |x: f32, y: f32| -> Option<P> {
        let t = if m.systeme == 5 { cubes.iter().rev().map(|q| cube(x, y, q.0, q.1, q.2)).find(|t| *t > 0) } else { l.iter().rev().map(|q| ton(m.systeme, q, x, y)).find(|t| *t > 0) };
        if let Some(t) = t {
            let tache = t > 1 && t < 5 && rnd(x as i32 / 2, y as i32 / 2, rang ^ 0x51) > 0.93;
            return pxh(if tache { teinte } else { gamme[t as usize] }, G::Flat, 0.4 + t as f32 * 0.1, if metal { 0.9 } else { 0.5 });
        }
        // La gangue.
        let (dx, dy) = ((x - 16.0) / 13.5, (y - 26.5) / 4.5);
        let d = dx * dx + dy * dy + (noise(x / 32.0, y / 32.0, 6, rang) - 0.5) * 0.5;
        if d > 1.0 {
            return None;
        }
        pxh(if d > 0.78 { 0x3C3C40 } else if dy < -0.3 { 0x9A9A9E } else if rnd(x as i32 / 2, y as i32 / 2, rang) > 0.7 { 0x727276 } else { 0x86868A }, G::Flat, 0.3, 0.0)
    };
    shape(N, rang, false, point)
}

/// Une roche a cristaux, et les trois dessins du laboratoire (le ballon, le verre vide, la fiole).
pub fn bloc(b: u32, f: Tile) -> Option<Art> {
    if b == LABORATOIRE {
        return [0x3EB4C8u32, 0xD4E8EE, 0xC84A8A].get(f as usize).map(|c| {
            let c = *c;
            shape(N, 7000 + f, true, move |x, y| {
                let reflet = (x as i32 + y as i32).rem_euclid(16) < 3;
                pxh(if x < 2.0 || y < 2.0 { art::shade(c, 1.3) } else if x > 30.0 || y > 30.0 { art::shade(c, 0.7) } else if reflet { art::shade(c, 1.2) } else { c }, G::Glow, 0.5, 0.8)
            })
        });
    }
    let c = mineraux::CRISTAUX.iter().find(|c| c.0 == b && f == 0)?.1;
    let graine = 7100 + b;
    let gamme = [0, art::shade(c, 0.4), art::shade(c, 0.7), c, art::shade(c, 1.2), art::shade(c, 1.45)];
    let l: Vec<Cristal> = [(7.0, 14.0, 6.0, 12.0, 0.2), (15.0, 13.0, 5.0, 9.0, -0.3), (24.0, 17.0, 7.0, 14.0, 0.1), (10.0, 29.0, 7.0, 12.0, -0.15), (18.0, 27.0, 5.0, 9.0, 0.35), (26.0, 30.0, 5.0, 9.0, -0.2)].map(|(x, pied, large, haut, penche)| Cristal { x, pied, large, haut, penche }).into();
    Some(shape(N, graine, true, move |x, y| {
        if let Some(t) = l.iter().map(|q| ton(3, q, x, y)).find(|t| *t > 0) {
            return pxh(gamme[t as usize], G::Glow, 0.5 + t as f32 * 0.08, 0.8);
        }
        let creux = l.iter().any(|q| ton(3, &Cristal { large: q.large + 4.0, haut: q.haut + 3.0, pied: q.pied + 1.5, ..*q }, x, y) > 0);
        let n = rnd(x as i32 / 2, y as i32 / 2, graine);
        pxh(if creux { 0x4A4A4E } else if n > 0.75 { 0x949496 } else if n > 0.4 { 0x868688 } else if n > 0.15 { 0x7A7A7C } else { 0x6E6E70 }, G::Fine, if creux { 0.1 } else { 0.5 }, 0.0)
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les 118 cases et un mineral sur vingt : ils se dessinent, et ne se confondent pas.
    #[test]
    fn chaque_element_et_chaque_mineral_se_dessine() {
        let mut vus = std::collections::HashMap::new();
        for t in (T_ELEMENTS..).take(elements::COMBIEN).chain((T_MINERAUX..).take(mineraux::tous().len()).step_by(20)) {
            let a = art(t).unwrap_or_else(|| panic!("{t:#x}"));
            let n = a.px.iter().filter(|p| **p != 0).count();
            assert!((180..=900).contains(&n), "{t:#x} : {n} pixels");
            assert!(vus.insert(a.px, t).is_none(), "{t:#x} ressemble a un autre");
        }
        assert!(art(T_ELEMENTS + elements::COMBIEN as Tile).is_none() && art(T_MINERAUX + mineraux::tous().len() as Tile).is_none());
    }

    /// Une planche a regarder : EPICUBE_PLANCHE=/chemin cargo test ... -- --ignored planche_des_mineraux.
    #[test]
    #[ignore]
    fn planche_des_mineraux() {
        let Ok(ou) = std::env::var("EPICUBE_PLANCHE") else { return };
        let mut l: Vec<Art> = ["H", "Fe", "Au", "U", "O", "He", "Cl", "Si", "Na", "Nd", "Og", "Al"].iter().filter_map(|s| elements::du_symbole(s)).filter_map(|z| art(T_ELEMENTS + z as Tile - 1)).collect();
        l.extend(mineraux::CRISTAUX.iter().filter_map(|c| bloc(c.0, 0)));
        let connus = "quartz malachite azurite pyrite fluorite galene halite calcite orthose biotite almandin beryl topaze zircon rutile cinabre soufre opale rhodochrosite wulfenite vanadinite stibine chalcopyrite tourmaline schorl franklinite cuivre or argent".split(' ');
        l.extend(connus.filter_map(mineraux::rang).chain((0..mineraux::tous().len()).step_by(97)).filter_map(|k| art(T_MINERAUX + k as Tile)));
        crate::pixel_terre::tests::planche(&l, &ou);
    }
}
