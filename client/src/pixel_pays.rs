//! Les textures des pays : elles n'ont pas de case dans l'atlas du jeu d'origine, `pages` les dessine la premiere fois
//! qu'on les voit. Ici, celles des portails : la pierre de passage, le voile et le sceau de chaque pays. Voiles et
//! sceaux se dessinent d'apres les couleurs de la fiche du pays (`terre::Nation`) : un pays de plus n'a rien a ajouter,
//! que l'embleme de son sceau.
use crate::atlas::TILE;
use crate::pixels::art::noise;
use crate::pixels::natif::Art;
use crate::pixels::objets::{px, pxh, shape, P, G};
use shared::blocks::Tile;
use shared::portail as pt;
use shared::terre::{Terre, GLOBE, JAPON, SUISSE, USA};

/// Le cote du dessin, comme les blocs du jeu.
const N: usize = 32;

/// Les pixels (RGBA, une tuile) d'une texture de pays du jeu ; None si ce n'en est pas une.
pub fn pixels(tile: Tile) -> Option<Vec<u8>> {
    let art = if tile == pt::TUILE_PASSAGE {
        passage()
    } else if let Some(n) = pt::mondes().chain([shared::terre::GLOBE]).find(|d| pt::voile_vers(*d).and_then(pt::tile) == Some(tile)) {
        voile(n)
    } else if let Some(n) = (pt::SCEAU_JAPON..pt::ITEMS_END).find(|s| pt::icon(*s) == Some(tile)).and_then(pt::ouvre) {
        sceau(n)
    } else if let Some(a) = crate::pixel_science::art(tile) {
        a
    } else if let Some(a) = crate::pixel_cristaux::art(tile) {
        a
    } else if let Some(a) = crate::pixel_suisse_alpage::art(tile) {
        a
    } else if let Some(a) = crate::pixel_suisse_ferme::art(tile) {
        a
    } else {
        crate::pixel_usa::art(tile)?
    };
    let k = TILE / N;
    Some((0..TILE * TILE).flat_map(|i| {
        let c = art.px[i / TILE / k * N + i % TILE / k];
        if c >> 24 == 0 { [0; 4] } else { [(c >> 16) as u8, (c >> 8) as u8, c as u8, 255] }
    }).collect())
}

/// La pierre de passage : une pierre d'un gris bleute, taillee en bloc, et sur chaque face une rose des vents d'akagane
/// incrustee, une pointe vers chaque pays.
fn passage() -> Art {
    shape(N, 4101, false, |x, y| {
        let (x, y) = (x.floor(), y.floor());
        let bord = x.min(y).min(31.0 - x).min(31.0 - y);
        let haut = x < 31.0 - x && x <= y.min(31.0 - y) || y < 31.0 - y && y <= x.min(31.0 - x);
        // Le chant du bloc : clair en haut a gauche, sombre en bas a droite.
        if bord < 1.0 {
            return pxh(if haut { 0x9AA6B4 } else { 0x4C5664 }, G::Stone, 0.7, 0.0);
        }
        if bord < 3.0 {
            return pxh(0x76818F, G::Stone, 0.65, 0.0);
        }
        if bord < 4.0 {
            return pxh(if haut { 0x4C5664 } else { 0x8C98A6 }, G::Stone, 0.4, 0.0);
        }
        // La rose : quatre grandes pointes, quatre petites, un coeur de poudre de zinc.
        let (dx, dy) = (x - 15.5, y - 15.5);
        let (a, b) = (dx.abs(), dy.abs());
        if a + b <= 2.0 {
            return pxh(0xFFD98A, G::Flat, 0.8, 0.6);
        }
        let grande = (a * 3.6 + b <= 11.5) || (b * 3.6 + a <= 11.5);
        let petite = (a - b).abs() <= 1.0 && a + b <= 13.0;
        if grande || petite {
            // Chaque pointe a sa moitie claire et sa moitie sombre.
            let clair = if a < b { dx < 0.0 } else { dy < 0.0 };
            return pxh(if clair { 0xE08A52 } else { 0xA8552C }, G::Metal, 0.75, 0.5);
        }
        pxh(0x66717F, G::Stone, 0.45, 0.0)
    })
}

/// Le voile d'un pays : des remous lents dans ses couleurs, quelques eclats.
fn voile(terre: Terre) -> Art {
    let [fond, remous, eclat] = pt::couleurs(terre).unwrap_or_default();
    shape(N, 4201 + terre, true, move |x, y| {
        let (u, v) = (x / 32.0, y / 32.0);
        let tau = std::f32::consts::TAU;
        let onde = ((u * tau).sin() * 3.0 + v * 16.0 + ((v * 2.0 + u) * tau).cos() * 3.0).rem_euclid(8.0);
        if noise(u, v, 16, 4301 + terre) > 0.87 {
            px(eclat, G::Flat)
        } else if onde < 2.6 {
            px(remous, G::Glow)
        } else if onde < 5.0 {
            px(moitie(fond, remous), G::Glow)
        } else {
            px(fond, G::Glow)
        }
    })
}

fn moitie(a: u32, b: u32) -> u32 {
    ((a & 0xFEFEFE) >> 1) + ((b & 0xFEFEFE) >> 1)
}

/// Le sceau d'un pays : un disque d'akagane cercle de laiton, l'email du pays au milieu, son embleme dessus.
fn sceau(terre: Terre) -> Art {
    let [fond, _, eclat] = pt::couleurs(terre).unwrap_or_default();
    shape(N, 4401 + terre, false, move |x, y| {
        let (dx, dy) = (x - 16.0, y - 16.0);
        let r = (dx * dx + dy * dy).sqrt();
        if r > 13.4 {
            return None;
        }
        let clair = dx + dy < 0.0;
        if r > 12.2 {
            return pxh(0x5A2E16, G::Flat, 0.4, 0.0);
        }
        if r > 9.2 {
            // Le cercle, et ses huit clous.
            let angle = dy.atan2(dx) / std::f32::consts::TAU * 8.0;
            if (angle - angle.round()).abs() < 0.09 && (10.1..11.5).contains(&r) {
                return pxh(0xFFE9A8, G::Flat, 0.9, 0.7);
            }
            return pxh(if clair { 0xE9A25F } else { 0xB4662F }, G::Metal, 0.75, 0.6);
        }
        if r > 8.2 {
            return pxh(0x5A2E16, G::Flat, 0.35, 0.0);
        }
        if let Some(c) = coeur(terre).filter(|_| if terre == GLOBE { terres(dx, dy, r) } else { r < 2.4 }) {
            return px(c, G::Fine).map(|p: P| P { h: 0.5, s: 0.3, ..p });
        }
        embleme(terre, dx, dy, r).then(|| px(eclat, G::Flat)).unwrap_or_else(|| px(fond, G::Fine)).map(|p: P| P { h: 0.5, s: 0.3, ..p })
    })
}

/// La couleur du milieu de l'embleme, s'il n'est pas tout blanc : les fleurons de l'edelweiss sont jaunes.
fn coeur(terre: u32) -> Option<u32> {
    match terre {
        SUISSE => Some(0xE8B83A),
        GLOBE => Some(0x5DB85A),
        _ => None,
    }
}

/// Les continents du petit globe, sur le sceau de la Terre : l'Europe et l'Afrique, un bout d'Amerique.
fn terres(dx: f32, dy: f32, r: f32) -> bool {
    let ile = |x: f32, y: f32, a: f32, b: f32| ((dx - x) / a).powi(2) + ((dy - y) / b).powi(2) < 1.0;
    r < 6.2 && (ile(1.6, -3.4, 2.6, 1.5) || ile(1.4, 1.2, 2.6, 2.0) || ile(2.2, 3.4, 1.4, 2.2) || ile(-4.6, 0.6, 1.6, 2.8))
}

/// Le signe d'un pays, en blanc sur son email : le disque du soleil, une etoile a cinq branches, un
/// edelweiss.
fn embleme(terre: u32, dx: f32, dy: f32, r: f32) -> bool {
    match terre {
        JAPON => r < 4.6,
        USA => {
            let tau = std::f32::consts::TAU;
            // L'etoile : le rayon de son bord, selon l'angle depuis sa pointe du haut.
            let a = ((dx.atan2(-dy) / tau * 5.0).rem_euclid(1.0) - 0.5).abs() * 2.0;
            let (pointe, creux) = (7.2f32, 2.9f32);
            let t = (1.0 - a) * tau / 10.0;
            let (bx, by) = (creux * (tau / 10.0).cos(), creux * (tau / 10.0).sin());
            // La droite de la pointe (angle 0) au creux (angle 36 degres).
            let d = pointe * by / ((pointe - bx) * t.sin() + by * t.cos());
            r < d
        }
        SUISSE => {
            // Sept petales pointus autour du coeur (voir `coeur`) ; sept, pour que rien n'y fasse une croix.
            let tour = dx.atan2(-dy) / std::f32::consts::TAU * 7.0;
            let ecart = ((tour - tour.round()) * std::f32::consts::TAU / 7.0 * r).abs();
            r < 2.8 || r < 8.0 && ecart < (1.75 * (1.0 - ((r - 4.6) / 3.4).powi(2)).max(0.0).sqrt()).max(0.1)
        }
        // Le globe, cercle d'air : ses terres sont vertes (voir `terres`).
        GLOBE => (6.2..7.3).contains(&r),
        // Un pays dont l'embleme n'est pas encore dessine : un losange.
        _ => dx.abs() + dy.abs() < 5.5,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chaque texture de pays du jeu se dessine : la pierre et les voiles couvrent leur case, les sceaux se detourent, et
    /// deux pays ne se confondent pas.
    #[test]
    fn chaque_texture_de_pays_se_dessine() {
        let mut vues = std::collections::HashSet::new();
        for t in pt::TUILE_PASSAGE..pt::TUILES_END {
            let px = pixels(t).unwrap_or_else(|| panic!("la texture {t}"));
            assert_eq!(px.len(), TILE * TILE * 4);
            let pleins = px.chunks(4).filter(|p| p[3] == 255).count();
            if t < pt::TUILE_SCEAUX {
                assert_eq!(pleins, TILE * TILE);
            } else {
                assert!((TILE * TILE / 3..TILE * TILE * 4 / 5).contains(&pleins), "{pleins}");
            }
            assert!(px.chunks(4).collect::<std::collections::HashSet<_>>().len() >= 5, "pas un aplat");
            assert!(vues.insert(px));
        }
        assert!(pixels(pt::TUILES_END).is_none());
    }

    /// Le rendu des textures, pour les regarder : `cargo test -p client --lib -- --ignored planche_des_pays`.
    #[test]
    #[ignore]
    fn planche_des_pays() {
        let n = (pt::TUILES_END - pt::TUILE_PASSAGE) as usize;
        let k = 4;
        let (w, h) = (n * TILE * k, TILE * k);
        let mut img = vec![0u8; w * h * 4];
        for t in 0..n {
            let px = pixels(pt::TUILE_PASSAGE + t as Tile).unwrap();
            for y in 0..h {
                for x in 0..TILE * k {
                    let i = (y / k * TILE + x / k) * 4;
                    let p = if px[i + 3] == 0 { [40, 44, 52, 255] } else { [px[i], px[i + 1], px[i + 2], 255] };
                    let o = (y * w + t * TILE * k + x) * 4;
                    img[o..o + 4].copy_from_slice(&p);
                }
            }
        }
        let f = std::env::temp_dir().join("planche_des_pays.png");
        assert!(crate::gfx::save_png(&f, &img, w as u32, h as u32));
        println!("{}", f.display());
    }
}
