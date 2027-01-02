//! Les textures des richesses du sous-sol de la vraie Terre : minerais, couches, lingots, blocs de metal, pierres fines.
//! Comme celles des pays, elles se dessinent a la demande, chacune d'apres ses couleurs.
use crate::pixel_usa::{image, Toile, N};
use crate::pixels::art::{self, noise, rnd};
use crate::pixels::natif::Art;
use crate::pixels::objets::{pxh, shape, G};
use shared::apport::*;
use shared::blocks::Tile;

/// Les lingots, leur couleur.
const LINGOTS: &[(u32, u32)] = &[(LINGOT_ARGENT, 0xD4DCE4), (LINGOT_ETAIN, 0xC6CCC8), (LINGOT_PLOMB, 0x6E7688), (LINGOT_ZINC, 0xA8B8C0), (LINGOT_NICKEL, 0xC8C2A8), (LINGOT_COBALT, 0x4A6EC8), (LINGOT_CHROME, 0xB4CCD4), (LINGOT_PLATINE, 0xE6EAE4), (LINGOT_TITANE, 0x94989E), (LINGOT_ALUMINIUM, 0xDCE2E8), (LINGOT_TUNGSTENE, 0x585E64), (LINGOT_MOLYBDENE, 0x9CA8BC), (LINGOT_MANGANESE, 0x9A8A92), (LINGOT_VANADIUM, 0x8AA0A4), (LINGOT_NIOBIUM, 0xA4A0B4), (LINGOT_TANTALE, 0x7C84A0), (LINGOT_ANTIMOINE, 0xB0C0CC), (LINGOT_LITHIUM, 0xE0D8DE), (LINGOT_URANIUM, 0x5E7A4A), (LINGOT_TERRES_RARES, 0xD8B48C)];
const METAUX: &[(u32, u32)] = &[(BLOC_ARGENT, 0xD4DCE4), (BLOC_ETAIN, 0xC6CCC8), (BLOC_PLOMB, 0x6E7688), (BLOC_ZINC, 0xA8B8C0), (BLOC_NICKEL, 0xC8C2A8), (BLOC_COBALT, 0x4A6EC8), (BLOC_CHROME, 0xB4CCD4), (BLOC_PLATINE, 0xE6EAE4), (BLOC_TITANE, 0x94989E), (BLOC_ALUMINIUM, 0xDCE2E8), (BLOC_TUNGSTENE, 0x585E64), (BLOC_MOLYBDENE, 0x9CA8BC), (BLOC_MANGANESE, 0x9A8A92), (BLOC_VANADIUM, 0x8AA0A4), (BLOC_NIOBIUM, 0xA4A0B4), (BLOC_TANTALE, 0x7C84A0), (BLOC_ANTIMOINE, 0xB0C0CC), (BLOC_LITHIUM, 0xE0D8DE), (BLOC_URANIUM, 0x5E7A4A), (BLOC_TERRES_RARES, 0xD8B48C)];
const PIERRERIES: &[(u32, [u32; 3])] = &[(BLOC_EMERAUDE, [0x0A6A34, 0x1EB05A, 0x84F4A8]), (BLOC_RUBIS, [0x7A0A28, 0xD01848, 0xFC7E98]), (BLOC_SAPHIR, [0x10247E, 0x2A50D0, 0x88B0FC]), (BLOC_OPALE, [0x7AB8C0, 0xE4D4EC, 0xFCFCF0]), (BLOC_JADE, [0x2A6A44, 0x5CA474, 0xB4E0BC]), (BLOC_AMETHYSTE, [0x4E1E86, 0x8E48C8, 0xD4A0F8]), (BLOC_TOPAZE, [0xA0540A, 0xE89A28, 0xFCDC88]), (BLOC_GRENAT, [0x4A0A14, 0x8E1C2A, 0xDC6464])];
const BRUTS: &[(u32, [u32; 3])] = &[(ARGENT_BRUT, [0x7A8088, 0xB8C2CC, 0xF0F6FA]), (ETAIN_BRUT, [0x4A3A30, 0x7A5E48, 0xC8B49C]), (PLOMB_BRUT, [0x3E4450, 0x666E80, 0xA8B0C0]), (ZINC_BRUT, [0x5A3E22, 0x9A6E34, 0xE0B060]), (NICKEL_BRUT, [0x6E5E30, 0xB09A54, 0xE8D898]), (COBALT_BRUT, [0x1E3A8A, 0x3A62C8, 0x8AB0F4]), (CHROME_BRUT, [0x1E2224, 0x3A4246, 0x8E9CA2]), (PLATINE_BRUT, [0x8A9094, 0xC4CCCC, 0xFCFFFC]), (TITANE_BRUT, [0x26201E, 0x4E423E, 0x9A8C88]), (TUNGSTENE_BRUT, [0x2A2622, 0x5E503C, 0xB89C68]), (MOLYBDENE_BRUT, [0x4E5664, 0x828EA4, 0xC4D0E4]), (MANGANESE_BRUT, [0x241C22, 0x4A3A46, 0x86707E]), (VANADIUM_BRUT, [0x7A2A12, 0xC24E20, 0xF49A54]), (NIOBIUM_BRUT, [0x2E2824, 0x6A5648, 0xB49C84]), (TANTALE_BRUT, [0x1C1E28, 0x40465C, 0x8088A8]), (ANTIMOINE_BRUT, [0x586470, 0x90A2B0, 0xDCECF4]), (LITHIUM_BRUT, [0x9A6A8A, 0xD8A4C6, 0xFCE0F2]), (URANIUM_BRUT, [0x3E5A10, 0x82B428, 0xD8F466]), (TERRES_RARES_BRUT, [0x7A4A1E, 0xC8803A, 0xF4C482])];
const MINERAUX: &[(u32, [u32; 3])] = &[(PHOSPHATE, [0x6A6242, 0x9C9266, 0xD4CCA0]), (POTASSE, [0xA84A34, 0xDC7C5C, 0xFCC4AC]), (GRAPHITE, [0x141618, 0x2C3034, 0x6A7278]), (BARYTINE, [0xA89A7E, 0xD6CAAC, 0xFAF2DC]), (MAGNESITE, [0xB4B0A8, 0xDCD8D0, 0xFFFFFA]), (MICA, [0x6E5A34, 0xB49A5C, 0xF4E4A8]), (TALC, [0x7E9A8A, 0xB4CCBC, 0xE8F8EC]), (KAOLIN, [0xC4B8AC, 0xE8DED2, 0xFFFAF2]), (AMIANTE, [0x5E7472, 0x9CB4AE, 0xE2F2EC]), (ZIRCON, [0x7A3418, 0xB8602E, 0xF0A878]), (BERYL, [0x5E9AA0, 0x9CD0D0, 0xE0FCF8]), (CINABRE, [0x7A0E14, 0xC42028, 0xFA6A5E])];
const GEMMES: &[(u32, [u32; 3])] = &[(EMERAUDE, [0x0A6A34, 0x1EB05A, 0x84F4A8]), (RUBIS, [0x7A0A28, 0xD01848, 0xFC7E98]), (SAPHIR, [0x10247E, 0x2A50D0, 0x88B0FC]), (OPALE, [0x7AB8C0, 0xE4D4EC, 0xFCFCF0]), (JADE, [0x2A6A44, 0x5CA474, 0xB4E0BC]), (AMETHYSTE, [0x4E1E86, 0x8E48C8, 0xD4A0F8]), (TOPAZE, [0xA0540A, 0xE89A28, 0xFCDC88]), (GRENAT, [0x4A0A14, 0x8E1C2A, 0xDC6464])];

pub fn bloc(b: u32, f: Tile) -> Option<Art> {
    if !neuf(b).is_some_and(|n| n.pays == "terre") {
        return None;
    }
    if plante_de(b) {
        return plante(b, f);
    }
    if b == LABORATOIRE || shared::planete::mineraux::CRISTAUX.iter().any(|c| c.0 == b) {
        return crate::pixel_cristaux::bloc(b, f);
    }
    if b == HERBE_BRULEE {
        return Some(brulee(f));
    }
    if f > 0 {
        return None;
    }
    let graine = 9000 + (b - BLOCS) * 16;
    let roche = || art::stone(&vec![('d', 0x6E6E70), ('a', 0x7A7A7C), ('b', 0x868688), ('c', 0x949496)], N, 300);
    let minerai = |t: [u32; 3], brille: f32| art::ore(&roche(), &vec![('k', t[0]), ('o', t[1]), ('h', t[2])], brille, graine);
    if let Some(m) = METAUX.iter().find(|m| m.0 == b) {
        return Some(plaque(m.1));
    }
    if let Some(m) = PIERRERIES.iter().find(|m| m.0 == b) {
        return Some(facettes(m.1, graine));
    }
    Some(match b {
        MINERAI_ARGENT => minerai([0x7A8088, 0xB8C2CC, 0xF0F6FA], 0.5),
        MINERAI_ETAIN => minerai([0x4A3A30, 0x7A5E48, 0xC8B49C], 0.5),
        MINERAI_PLOMB => minerai([0x3E4450, 0x666E80, 0xA8B0C0], 0.5),
        MINERAI_ZINC => minerai([0x5A3E22, 0x9A6E34, 0xE0B060], 0.5),
        MINERAI_NICKEL => minerai([0x6E5E30, 0xB09A54, 0xE8D898], 0.5),
        MINERAI_COBALT => minerai([0x1E3A8A, 0x3A62C8, 0x8AB0F4], 0.5),
        MINERAI_CHROME => minerai([0x1E2224, 0x3A4246, 0x8E9CA2], 0.5),
        MINERAI_PLATINE => minerai([0x8A9094, 0xC4CCCC, 0xFCFFFC], 0.5),
        MINERAI_TITANE => minerai([0x26201E, 0x4E423E, 0x9A8C88], 0.5),
        MINERAI_TUNGSTENE => minerai([0x2A2622, 0x5E503C, 0xB89C68], 0.5),
        MINERAI_MOLYBDENE => minerai([0x4E5664, 0x828EA4, 0xC4D0E4], 0.5),
        MINERAI_MANGANESE => minerai([0x241C22, 0x4A3A46, 0x86707E], 0.5),
        MINERAI_VANADIUM => minerai([0x7A2A12, 0xC24E20, 0xF49A54], 0.5),
        MINERAI_NIOBIUM => minerai([0x2E2824, 0x6A5648, 0xB49C84], 0.5),
        MINERAI_TANTALE => minerai([0x1C1E28, 0x40465C, 0x8088A8], 0.5),
        MINERAI_ANTIMOINE => minerai([0x586470, 0x90A2B0, 0xDCECF4], 0.5),
        MINERAI_LITHIUM => minerai([0x9A6A8A, 0xD8A4C6, 0xFCE0F2], 0.5),
        MINERAI_URANIUM => minerai([0x3E5A10, 0x82B428, 0xD8F466], 0.5),
        MINERAI_TERRES_RARES => minerai([0x7A4A1E, 0xC8803A, 0xF4C482], 0.5),
        COUCHE_PHOSPHATE => couche([0x6A6242, 0x9C9266, 0xD4CCA0], graine),
        COUCHE_POTASSE => couche([0xA84A34, 0xDC7C5C, 0xFCC4AC], graine),
        MINERAI_SOUFRE => minerai([0xA08A10, 0xE0CC2C, 0xFCF494], 0.35),
        MINERAI_GRAPHITE => minerai([0x141618, 0x2C3034, 0x6A7278], 0.35),
        MINERAI_SPATH_FLUOR => minerai([0x4A2A80, 0x8450C8, 0xCCA8F8], 0.35),
        MINERAI_BARYTINE => minerai([0xA89A7E, 0xD6CAAC, 0xFAF2DC], 0.35),
        MINERAI_MAGNESITE => minerai([0xB4B0A8, 0xDCD8D0, 0xFFFFFA], 0.35),
        MINERAI_MICA => minerai([0x6E5A34, 0xB49A5C, 0xF4E4A8], 0.35),
        COUCHE_TALC => couche([0x7E9A8A, 0xB4CCBC, 0xE8F8EC], graine),
        COUCHE_KAOLIN => couche([0xC4B8AC, 0xE8DED2, 0xFFFAF2], graine),
        MINERAI_AMIANTE => minerai([0x5E7472, 0x9CB4AE, 0xE2F2EC], 0.35),
        MINERAI_ZIRCON => minerai([0x7A3418, 0xB8602E, 0xF0A878], 0.35),
        MINERAI_BERYL => minerai([0x5E9AA0, 0x9CD0D0, 0xE0FCF8], 0.35),
        MINERAI_CINABRE => minerai([0x7A0E14, 0xC42028, 0xFA6A5E], 0.35),
        GANGUE_EMERAUDE => minerai([0x0A6A34, 0x1EB05A, 0x84F4A8], 0.9),
        GANGUE_RUBIS => minerai([0x7A0A28, 0xD01848, 0xFC7E98], 0.9),
        GANGUE_SAPHIR => minerai([0x10247E, 0x2A50D0, 0x88B0FC], 0.9),
        GANGUE_OPALE => minerai([0x7AB8C0, 0xE4D4EC, 0xFCFCF0], 0.9),
        GANGUE_JADE => minerai([0x2A6A44, 0x5CA474, 0xB4E0BC], 0.9),
        GANGUE_AMETHYSTE => minerai([0x4E1E86, 0x8E48C8, 0xD4A0F8], 0.9),
        GANGUE_TOPAZE => minerai([0xA0540A, 0xE89A28, 0xFCDC88], 0.9),
        GANGUE_GRENAT => minerai([0x4A0A14, 0x8E1C2A, 0xDC6464], 0.9),
        BAUXITE => pisolites(graine),
        GRES_PETROLIFERE => impregne(0xB89A6C, [0x14110E, 0x2A221A], graine),
        GRES_GAZIER => bulles(graine),
        SABLE_BITUMINEUX => impregne(0x4A3C2E, [0x0E0C0A, 0x1E1812], graine),
        SCHISTE_BITUMINEUX => feuillets(graine),
        NAPPE_PETROLE => brut(graine),
        SABLE_CORAIL => art::sand(&crate::pixel_usa::trois([0xD9D2C2, 0xEAE4D5, 0xF8F4E9]), N, graine),
        HYDRATE_DE_METHANE => art::packed_ice(&[0xBCD0D8, 0xD0E2E8, 0xE4F2F6, 0xF8FEFF], 0x8AA8B4, N, graine),
        _ => return None,
    })
}

/// L'herbe brulee : de la suie, des chaumes et un peu de cendre sur la terre ; son bord noirci retombe sur les cotes.
fn brulee(f: Tile) -> Art {
    let terre = || art::dirt(&vec![('a', 0x5E4030), ('b', 0x7A5540), ('c', 0x8E6A4E), ('d', 0xA88462)], N, 21);
    match f {
        0 => {
            let mut a = art::grass(&vec![('a', 0x1B1816), ('b', 0x26221F), ('c', 0x332D28), ('d', 0x453C33)], N, 9700);
            for k in 0..30 {
                let (x, y) = ((rnd(k, 0, 9700) * N as f32) as usize % N, (rnd(k, 1, 9700) * N as f32) as usize % N);
                // Un chaume, deux pixels debout ; ou une paillette de cendre.
                let (c, long) = if k % 3 == 0 { (0x8A847C, 1) } else { ([0x6E5A3A, 0x59482F][k as usize % 2], 2) };
                for dy in 0..long {
                    let i = (y + dy) % N * N + x;
                    (a.px[i], a.h[i]) = (0xFF00_0000 | c, 210);
                }
            }
            a
        }
        1 => terre().over(&art::cap(&vec![('g', 0x26221F), ('h', 0x3A332D), ('d', 0x1B1816)], N, 17, true)),
        _ => terre(),
    }
}

/// Une couche : la roche tendre toute de sa couleur, en lits.
fn couche(t: [u32; 3], graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let n = noise(x / 32.0, y / 32.0, 4, graine);
        let lit = ((y + n * 5.0) / 4.0).floor() as i32;
        let r = rnd(lit.rem_euclid(8), 3, graine);
        let c = if r > 0.66 { t[2] } else if r > 0.25 { t[1] } else { art::shade(t[1], 0.86) };
        pxh(c, G::Fine, 0.4 + 0.3 * r, 0.05)
    })
}

/// Un bloc de metal : une plaque au bord releve, quatre rivets.
fn plaque(c: u32) -> Art {
    shape(N, c, true, move |x, y| {
        let (x, y) = (x as i32, y as i32);
        let bord = x.min(y).min(31 - x).min(31 - y);
        let rivet = [6, 7, 24, 25].contains(&x) && [6, 7, 24, 25].contains(&y);
        let k = if rivet { if x % 2 == 0 && y % 2 == 0 { 1.25 } else { 0.72 } } else if bord < 2 { if x < 2 || y < 2 { 1.16 } else { 0.7 } } else if bord < 4 { 0.86 } else if (x + y) % 16 < 3 { 1.12 } else { 1.0 };
        pxh(art::shade(c, k), G::Flat, if bord < 2 || rivet { 0.8 } else { 0.5 }, 0.7)
    })
}

/// Un bloc de pierre fine : des facettes en diagonale.
fn facettes(t: [u32; 3], graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let (x, y) = (x as i32, y as i32);
        let (u, v) = ((x + y).rem_euclid(32) / 8, (x - y).rem_euclid(32) / 8);
        let arete = (x + y) % 8 == 0 || (x - y).rem_euclid(8) == 0;
        let c = if arete { t[2] } else { [t[1], art::shade(t[1], 1.14), art::shade(t[1], 0.86), t[1]][((u * 3 + v * 5 + (rnd(u, v, graine) * 2.0) as i32) % 4) as usize] };
        pxh(if x.min(y) == 0 || x.max(y) == 31 { t[0] } else { c }, G::Glow, 0.5, 0.8)
    })
}

/// La bauxite : une terre rouge pleine de petites billes.
fn pisolites(graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let c = art::cells(x / 32.0, y / 32.0, 7, 7, 0.7, graine);
        let r = rnd(c.id as i32, 5, graine);
        if c.f1 < 0.045 { pxh(if r > 0.5 { 0xD8794A } else { 0xE8B088 }, G::Fine, 0.8, 0.05) } else if c.f1 < 0.062 { pxh(0x7E3820, G::Flat, 0.2, 0.0) } else { pxh(if noise(x / 32.0, y / 32.0, 8, graine) > 0.5 { 0xA8502E } else { 0xB45C38 }, G::Fine, 0.4, 0.0) }
    })
}

/// Une roche dont les pores sont pleins d'huile.
fn impregne(grain: u32, huile: [u32; 2], graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let (u, v) = (x / 32.0, y / 32.0);
        let n = 0.6 * noise(u, v, 5, graine) + 0.4 * noise(u, v, 11, graine + 1);
        if n > 0.55 {
            return pxh(huile[(n < 0.62) as usize], G::Glow, 0.25, 0.7);
        }
        pxh(art::shade(grain, if (y as i32 / 4) % 2 == 0 { 0.92 } else { 1.04 }), G::Fine, 0.5, 0.0)
    })
}

/// Le petrole brut : noir, luisant, a peine brun ou il est mince.
fn brut(graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let n = 0.7 * noise(x / 32.0, y / 32.0, 3, graine) + 0.3 * noise(x / 32.0, y / 32.0, 8, graine + 1);
        pxh(if n < 0.42 { 0x0C0A08 } else if n < 0.58 { 0x13100C } else if n < 0.72 { 0x1C1710 } else { 0x2A2117 }, G::Glow, 0.2, 0.9)
    })
}

/// Le gres gazier : pale, crible de petites bulles.
fn bulles(graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let c = art::cells(x / 32.0, y / 32.0, 6, 6, 0.9, graine);
        if c.f1 < 0.03 { pxh(0x7C8A90, G::Flat, 0.1, 0.2) } else if c.f1 < 0.048 { pxh(0xE8E0C4, G::Flat, 0.8, 0.1) } else { pxh(if (y as i32 / 4) % 2 == 0 { 0xC0B694 } else { 0xCCC2A2 }, G::Fine, 0.5, 0.0) }
    })
}

/// Le schiste bitumineux : des feuillets bruns et noirs.
fn feuillets(graine: u32) -> Art {
    shape(N, graine, true, move |x, y| {
        let lit = ((y + 2.0 * noise(x / 32.0, y / 32.0, 3, graine)) / 2.0).floor() as i32;
        let r = rnd(lit.rem_euclid(16), 1, graine);
        pxh(if r > 0.7 { 0x6E5A42 } else if r > 0.35 { 0x4A3C2E } else { 0x2A221C }, G::Fine, 0.3 + 0.4 * r, 0.05)
    })
}

/// Les couleurs des tiges et des feuilles, puis celles de la fleur : `p` le petale, `q` sa lumiere, `r` son ombre, `y` le coeur.
fn gamme(p: u32, y: u32) -> Vec<(char, u32)> {
    vec![('t', 0x4E7A36), ('u', 0x3E6A30), ('v', 0x6A9A46), ('w', 0x8CB860), ('p', p), ('q', art::shade(p, 1.22)), ('r', art::shade(p, 0.72)), ('y', y), ('n', art::shade(y, 0.6)), ('b', 0x6E5238), ('B', 0x4E3A28)]
}

/// Une tete posee au bout d'une tige, pour chaque place ; des feuilles au pied.
fn semis(places: &[(i32, i32)], tete: &[&str], pied: &[&str], pal: &[(char, u32)]) -> Art {
    let mut t = Toile::new();
    let l = tete.iter().map(|r| r.len()).max().unwrap_or(1) as i32;
    for (k, (x, y)) in places.iter().enumerate() {
        // La tige se courbe un peu vers le pied.
        for h in *y..16 {
            t.p(x + if h > 11 { (8 - x).signum() } else { 0 }, h, if (h + k as i32) % 5 == 4 { 'v' } else { 't' });
        }
    }
    t.pose(0, 16 - pied.len() as i32, pied);
    for (x, y) in places {
        t.pose(x - l / 2, *y, tete);
    }
    t.art(pal)
}

const HERBE: &[&str] = &["..v....v...v....", "...v.u.v.u.v..u.", ".u.vu.uv.uv..uv.", "..uvuvuvuuvuvu..", "...uuvuuuvuuu..."];
const FEUILLES: &[&str] = &[".vv....v....vv..", ".uwv..uwv..vwu..", "..uwv.uwu.vwu...", "...uvuuvuuvu....", ".....uutuu......"];
const ROSETTE: &[&str] = &["...vv......vv...", ".vwwuv.vv.vuwwv.", "..uuwwuwwuwwuu..", "....uuuttuuu...."];
const COUPE: &[&str] = &[".q.q.", "pppqp", "pyyyp", "rpppr", ".r.r."];
const ETOILE: &[&str] = &["..q..", ".pqp.", "qqyqq", ".pqp.", "..p.."];
const RAYONS: &[&str] = &["..q.q..", ".q.p.q.", "..ppp..", "qppyppq", "..pyp..", ".q.p.q.", "..q.q.."];
const POMPON: &[&str] = &[".qpq.", "qpqpq", "pqpqr", "rprpr", ".rrr."];
const TULIPE: &[&str] = &["q.q.q", "pqpqp", "pqppr", "pyypr", ".prr."];

/// Des epis dresses, de haut en bas.
fn epis(places: &[(i32, i32, i32)], large: bool, pied: &[&str], pal: &[(char, u32)]) -> Art {
    let mut t = Toile::new();
    for (k, (x, haut, long)) in places.iter().enumerate() {
        t.tige(*x, *haut, 't');
        for h in 0..*long {
            let y = haut + h;
            t.p(*x, y, if h % 3 == 1 { 'q' } else { 'p' });
            if h > 0 {
                t.p(x - 1, y, if (h + k as i32) % 2 == 0 { 'q' } else { 'p' });
                t.p(x + 1, y, if (h + k as i32) % 2 == 0 { 'r' } else { 'p' });
            }
            if large && h > 1 && (h + k as i32) % 2 == 0 {
                t.p(x - 2, y, 'p');
                t.p(x + 2, y, 'r');
            }
        }
    }
    t.pose(0, 16 - pied.len() as i32, pied);
    t.art(pal)
}

/// Un buisson rond, seme de fleurs (`f` : une fleur sur tant de feuilles).
fn buisson(feuille: u32, f: u32, tete: &[&str], pal: &[(char, u32)], graine: u32) -> Art {
    let mut t = Toile::new();
    for y in 3..14i32 {
        for x in 0..16i32 {
            let d = ((x as f32 - 7.5) / 7.4).powi(2) + ((y as f32 - 8.0) / 5.6).powi(2);
            let r = rnd(x, y, graine);
            if d < 0.75 + 0.4 * r && r > 0.12 {
                t.p(x, y, if r > 0.72 { 'W' } else if y > 9 || r < 0.35 { 'U' } else { 'V' });
            }
        }
    }
    t.pose(6, 13, &[".BB.", "bB.b", ".bB."]);
    for k in 0..16 {
        let (x, y) = (1 + k % 4 * 4 + (k / 4) % 2, 2 + k / 4 * 3);
        if (rnd(k, 7, graine) * 100.0) as u32 <= f && ((x as f32 - 7.0) / 7.5).powi(2) + ((y as f32 - 7.0) / 6.0).powi(2) < 1.0 {
            t.pose(x - 1, y, tete);
        }
    }
    let mut pal = pal.to_vec();
    pal.extend([('U', art::shade(feuille, 0.72)), ('V', feuille), ('W', art::shade(feuille, 1.25))]);
    t.art(&pal)
}

/// Des feuilles raides qui partent du pied en eventail ; `n` feuilles, jusqu'a `haut` rangs.
fn eventail(t: &mut Toile, n: i32, haut: i32, sol: i32, c: [char; 2]) {
    for k in 0..n {
        let a = if n == 1 { 0.0 } else { k as f32 / (n - 1) as f32 * 2.0 - 1.0 };
        let long = haut as f32 * (1.0 - 0.45 * a * a);
        for h in 0..=(long * 2.0) as i32 {
            let v = h as f32 / (long * 2.0);
            let x = 7.5 + a * 7.4 * v.powf(0.8);
            let y = sol as f32 - long * v + a.abs() * 2.0 * v * v;
            let q = c[(k % 2) as usize];
            t.p(x.round() as i32, y.round() as i32, q);
            if v < 0.55 {
                t.p(x.round() as i32 + if a < 0.0 { 1 } else { -1 }, y.round() as i32, c[1 - (k % 2) as usize]);
            }
        }
    }
}

/// Un coussin ras, pique de fleurs.
fn coussin(feuille: u32, fleurs: u32, pal: &[(char, u32)], graine: u32) -> Art {
    let mut t = Toile::new();
    for x in 0..16i32 {
        let haut = 11 - (3.2 * (1.0 - ((x as f32 - 7.5) / 8.2).powi(2)).max(0.0).sqrt()) as i32 + (rnd(x, 1, graine) > 0.7) as i32;
        for y in haut..16 {
            let r = rnd(x, y, graine);
            t.p(x, y, if y == haut || r > 0.75 { 'W' } else if r < 0.35 || y > 13 { 'U' } else { 'V' });
        }
    }
    for k in 0..fleurs as i32 {
        let (x, y) = (1 + (rnd(k, 3, graine) * 13.0) as i32, 7 + (rnd(k, 4, graine) * 6.0) as i32);
        t.pose(x - 1, y - 1, &[".q.", "qyp", ".p."]);
    }
    let mut pal = pal.to_vec();
    pal.extend([('U', art::shade(feuille, 0.7)), ('V', feuille), ('W', art::shade(feuille, 1.28))]);
    t.art(&pal)
}

/// Une plante de deux blocs : seize rangs en haut (f = 1), seize en bas.
fn haute(f: Tile, pal: &[(char, u32)], dessiner: impl Fn(&mut dyn FnMut(i32, i32, char))) -> Art {
    let mut t = Toile::new();
    let de = if f == 1 { 0 } else { 16 };
    dessiner(&mut |x, y, c| t.p(x, y - de, c));
    t.art(pal)
}

fn touffe(t: [u32; 4], graine: u32) -> Art {
    art::tall_grass(&vec![('a', t[0]), ('b', t[1]), ('c', t[2]), ('d', t[3])], "abcd", N, graine)
}

/// Les plantes de la vraie Terre.
fn plante(b: u32, f: Tile) -> Option<Art> {
    let graine = 12_000 + (b - BLOCS) * 7;
    let trois = [(4, 3), (11, 2), (8, 6)];
    let deux = [(5, 2), (11, 4)];
    let bas = [(4, 6), (11, 5), (8, 9)];
    if f > 1 || f == 1 && !haute_de(b) {
        return None;
    }
    let g = |p: u32, y: u32| gamme(p, y);
    Some(match b {
        COQUELICOT => semis(&trois, COUPE, HERBE, &g(0xD8281E, 0x2A1418)),
        BLEUET => semis(&trois, &["q.p.q", ".pqp.", "pqyqp", ".prp.", "..v.."], HERBE, &g(0x3E62D8, 0x5A2E9A)),
        MARGUERITE => semis(&deux, RAYONS, HERBE, &g(0xE4E4E0, 0xF0C020)),
        TREFLE => semis(&bas, POMPON, &[".vv...vv...vv...", "vwwv.vwwv.vwwv..", "uvvu.uvvu.uvvu..", ".uu.t.uut..uu...", "...tuu.t.uut...."], &g(0xCC6CA4, 0xF0B0D0)),
        BOUTON_D_OR => semis(&trois, &[".q.q.", "qpqpq", ".pyp.", "..r.."], HERBE, &g(0xF4CC1C, 0xC89008)),
        BRUYERE => epis(&[(2, 5, 8), (5, 3, 9), (8, 4, 9), (11, 2, 10), (14, 5, 8)], false, &["..v.v.uv.v.u.v..", ".vu.vuvuvuvu.uv.", "..uuvuuvuuvuuu..", "...b.bb.bb.b...."], &g(0xB868AC, 0x8A4A80)),
        AJONC => buisson(0x466E32, 80, &["qp.", "pyr"], &g(0xF4C81C, 0xD89008), graine),
        LAVANDE => epis(&[(2, 4, 5), (5, 2, 6), (8, 3, 6), (11, 1, 6), (14, 4, 5)], false, &["..v..v..v..v..v.", ".vu.vu.vu.vu.v..", "..vuuvuuvuuvu...", "...uvuuvuuvu...."], &g(0x7E5EC4, 0x4A3488)),
        CISTE => buisson(0x5A7A4C, 45, &[".qp.", "qyyp", ".pr."], &g(0xF0A4C8, 0xF0C840), graine),
        SAUGE => epis(&[(4, 2, 7), (8, 4, 6), (12, 1, 8)], false, FEUILLES, &g(0x5660C4, 0x2E3484)),
        DIGITALE => epis(&[(5, 0, 11), (11, 3, 8)], true, FEUILLES, &g(0xCC5CA0, 0xF4D0E4)),
        EPILOBE => epis(&[(4, 2, 7), (8, 0, 8), (12, 3, 6)], true, &["..v..v..v.v..v..", ".v.vu.vuv.vu.v..", "..vu.vuuvu.uv...", "...uv.uv.uvu....", "....uuutuuu....."], &g(0xDC58A4, 0xF8C8E0)),
        PRIMEVERE => semis(&bas, COUPE, ROSETTE, &g(0xF2E684, 0xF0B020)),
        VIOLETTE => semis(&bas, &[".q.q.", "pp.pp", ".pyp.", "..p.."], ROSETTE, &g(0x6C48BC, 0xF4E070)),
        ANEMONE => semis(&bas, ETOILE, FEUILLES, &g(0xE8E4F0, 0xF0E070)),
        TULIPE_SAUVAGE => semis(&deux, TULIPE, &["..v..........v..", "..vv..v..v..vv..", "...wv.wv.wvvw...", "...uwvuwvuwu....", "....uuuuuuu....."], &g(0xE03A22, 0xF8D040)),
        PROTEE => semis(&[(8, 2)], &["..q...q..", ".qpq.qpq.", ".pqpqpqp.", "rpqyyyqpr", "rpyyyyypr", ".rpyyypr.", "..rprpr.."], &["..v..v..v..v..v.", "..wv.wv.wv.vw...", "...uwvuwvuwvu...", "....uvuuvuvu....", "...v.uutuu.v....", "....uu.t.uu....."], &g(0xE0708C, 0xF8E8DC)),
        ALOES => {
            let mut t = Toile::new();
            t.tige(8, 1, 'b');
            eventail(&mut t, 9, 9, 15, ['v', 'u']);
            t.pose(6, 0, &["..q..", ".qpq.", ".ppp.", "pprpp", "r.p.r"]);
            t.art(&g(0xE4602C, 0xF0B040))
        }
        EUPHORBE_CIERGE => {
            let mut t = Toile::new();
            for (x, haut) in [(2, 5), (5, 2), (8, 0), (11, 3), (14, 6)] {
                for y in haut..13 {
                    t.pose(x - 1, y, &[if y % 3 == 0 { "wvu" } else { "vvu" }]);
                }
                t.p(x, haut - 1, 'p');
            }
            t.pose(1, 12, &["uvvvvvvvvvvvvu", ".uuvvvvvvvvuu.", "...uubbbbuu...", ".....bbbB....."]);
            t.art(&g(0xE0C040, 0xD04030))
        }
        OISEAU_DE_PARADIS => {
            let mut t = Toile::new();
            eventail(&mut t, 7, 10, 15, ['u', 'v']);
            for (x, y) in [(4, 2), (10, 0)] {
                t.tige(x, y + 3, 't');
                t.pose(x - 1, y, &["..q.q", ".qpq.", "yypr.", "vvvvv"]);
            }
            t.art(&g(0xF48A1C, 0x3A4CD0))
        }
        HELICONIA => {
            let mut t = Toile::new();
            t.pose(0, 3, &[".vv..........vv.", ".vwv........vwv.", "..uwv......vwu..", "..uvwv....vwvu..", "...uwv....vwu...", "...uvwv..vwvu...", "....uwv..vwu....", "....uvw..wvu....", ".....uv..vu....."]);
            t.tige(8, 1, 't');
            for k in 0..5 {
                t.pose(if k % 2 == 0 { 8 } else { 5 }, 1 + k * 2, &[if k % 2 == 0 { "ppqy" } else { "yqpp" }]);
            }
            t.art(&g(0xD8301E, 0xF4C430))
        }
        BROMELIA => {
            let mut t = Toile::new();
            eventail(&mut t, 11, 10, 15, ['v', 'u']);
            t.pose(5, 4, &["..q...", ".qpq..", "qpppq.", "rpyypr", ".rppr.", "..rr.."]);
            t.art(&g(0xE0344C, 0xF8D840))
        }
        ORCHIDEE => semis(&[(4, 1), (9, 3), (12, 7)], &[".q.q.", "qp.pq", ".pyp.", "..r.."], ROSETTE, &g(0xD86CC8, 0xF8E890)),
        PHILODENDRON => {
            let mut t = Toile::new();
            for (x, y) in [(1, 6), (8, 5), (4, 1), (10, 10), (0, 11)] {
                t.tige(x + 3, y + 4, 't');
                t.pose(x, y, &[".vv.vv.", "vwwvwwv", "uwvwvwu", ".u.v.u.", "..uvu.."]);
            }
            t.art(&g(0x3E8A3A, 0x2A6A2A))
        }
        BANANIER => haute(f, &g(0xD8C838, 0x7A3A5A), |p| {
            for y in 8..32 {
                for x in 7..9 {
                    p(x, y, if (y + x) % 5 == 0 { 'B' } else { 'v' });
                }
            }
            for (s, y0, long) in [(-1, 6, 7), (1, 5, 7), (-1, 11, 7), (1, 10, 7), (-1, 2, 4), (1, 1, 5)] {
                for k in 0..=long {
                    let y = y0 - (k.min(4)) / 2 + (k - 3).max(0);
                    let x = if s > 0 { 8 + k } else { 7 - k };
                    p(x, y - 1, 'w');
                    p(x, y, 'v');
                    p(x, y + 1, if k % 3 == 2 { '.' } else { 'u' });
                    p(x, y + 2, if k % 2 == 0 && k > 1 { 'u' } else { '.' });
                }
            }
            for k in 0..4 {
                p(9 + k % 2, 13 + k, 'p');
                p(10 + k % 2, 13 + k, 'r');
            }
            p(10, 18, 'y');
            p(10, 19, 'n');
        }),
        GINGEMBRE => epis(&[(4, 1, 6), (11, 3, 6)], true, &[".v..v..v..v..v..", ".wv.wv.vw.vw.v..", "..wvuwvuvwuvw...", "v..uwvuuvwu..v..", ".wv.uwvvwu.vw...", "..uvuuttuuvu....", "....uuttuu......"], &g(0xDC2C3C, 0xF8D0D0)),
        SPINIFEX => touffe([0x7A7040, 0xA89C5C, 0xCCC07C, 0xE4DCA4], graine),
        BANKSIA => buisson(0x4E7050, 26, &["qp", "py", "qp", "rn"], &g(0xE8A83C, 0xB86A20), graine),
        GREVILLEE => buisson(0x64805C, 40, &["q.q", "ppr", ".r."], &g(0xE4483C, 0xF8B0A0), graine),
        PATTE_DE_KANGOUROU => semis(&trois, &["y.y.y", "pqpqp", ".ppr.", "..p.."], &["..v...v..v...v..", "..vu.vu.uv..uv..", "...vuvuuvuvuv...", "....uvuuvuvu...."], &g(0xC4281E, 0x5AA048)),
        PHORMIUM => {
            let mut t = Toile::new();
            t.tige(8, 0, 'b');
            t.pose(6, 0, &["..p..", "p.q.p", ".pbp."]);
            eventail(&mut t, 11, 13, 15, ['u', 'v']);
            t.art(&g(0xB04028, 0xE09040))
        }
        STIPE => touffe([0x9A9258, 0xC4BC84, 0xE4DEB4, 0xFAF6E0], graine),
        HERBE_DE_LA_PAMPA => haute(f, &g(0xE8DCC0, 0xF8F2E0), |p| {
            for (x, h) in [(4, 3), (8, 0), (12, 4)] {
                for y in h..32 {
                    p(x, y, 't');
                }
                for y in h..h + 11 {
                    let l = [0, 1, 1, 2, 2, 2, 2, 1, 1, 1, 0][(y - h) as usize];
                    for d in -l..=l {
                        p(x + d, y, if d < 0 { 'q' } else if d > 0 && (y + d) % 2 == 0 { 'r' } else { 'p' });
                    }
                }
            }
            for x in 0..16 {
                let long = 6 + (rnd(x, 2, 31) * 8.0) as i32;
                for y in 32 - long..32 {
                    p(x + (y - 24) / 6 * if x < 8 { -1 } else { 1 } * (y < 27) as i32, y, if x % 3 == 0 { 'w' } else if x % 3 == 1 { 'v' } else { 'u' });
                }
            }
        }),
        LOBELIE_GEANTE => haute(f, &g(0x7088B8, 0x4A5C94), |p| {
            for y in 1..27 {
                let l = if y < 4 { 1 } else if y < 18 { 3 } else { 2 };
                for d in -l..=l {
                    p(8 + d, y, if y > 18 { if (y + d) % 2 == 0 { 'v' } else { 'u' } } else if (y * 2 + d) % 3 == 0 { 'p' } else if d < 0 { 'w' } else { 'v' });
                }
            }
            for (s, y) in [(-1, 28), (1, 28), (-1, 25), (1, 25), (-1, 30), (1, 30)] {
                for k in 0..7 {
                    p(8 + s * (k + 1), y - k / 2, 'w');
                    p(8 + s * (k + 1), y + 1 - k / 2, 'u');
                }
            }
            for y in 27..32 {
                p(7, y, 'b');
                p(8, y, 'B');
                p(9, y, 'b');
            }
        }),
        PUYA => haute(f, &g(0x58B0A0, 0xF0C840), |p| {
            for y in 1..26 {
                let l = if y < 4 { 1 } else if y < 16 { 3 } else { 0 };
                for d in -l..=l {
                    p(8 + d, y, if l == 0 { 'b' } else if (y + d * 2) % 4 == 0 { 'y' } else if (y + d) % 2 == 0 { 'p' } else { 'r' });
                }
            }
            for k in 0..9 {
                let a = k as f32 / 4.0 - 1.0;
                for h in 0..16 {
                    let v = h as f32 / 15.0;
                    p((7.5 + a * 7.5 * v) as i32, 31 - (12.0 * v * (1.0 - 0.4 * a.abs())) as i32, if k % 2 == 0 { 'v' } else { 'u' });
                }
            }
        }),
        SAXIFRAGE => coussin(0x5E8A4A, 6, &g(0xF0D4E4, 0xE8C040), graine),
        LINAIGRETTE => semis(&[(3, 3), (7, 1), (12, 2), (10, 6)], &[".q.", "qpq", "qpp", ".r."], &["..v..v..v..v....", "..v.vu.vu.vu.v..", "...vuvuuvuuv...."], &g(0xECECE4, 0xD0D0C4)),
        DRYADE => coussin(0x4A7040, 4, &g(0xF0F0E8, 0xF4CC30), graine),
        SILENE => semis(&trois, &["q.q", "pyp", ".p."], HERBE, &g(0xE478AC, 0xF8E8F0)),
        YARETA => coussin(0x74B040, 0, &g(0xA8D060, 0xE8F0A0), graine),
        WELWITSCHIA => {
            let mut t = Toile::new();
            t.pose(0, 8, &["......pp.pp.....", "....vvrpvpr.v...", "..vwwvvbbvvwwv..", ".vwvuuwbBwuuvwv.", "vwu.vwwvvwwv.uwv", "wu.vwuuuuuuwv.uw", "b.vwu.b..b.uwv.b", ".bub........bub."]);
            t.art(&g(0xC06040, 0x8A3A28))
        }
        ROSE_DU_DESERT => {
            let mut t = Toile::new();
            t.pose(1, 1, &["..qp......qp..", ".qyypv..vqyyp.", "..pr.uv.u.pr..", "...bv.qp.vb...", "...bb.pyrbb...", "....bb.bbb....", ".....bbbb.....", ".....bBbb.....", "....bbBbbb....", "...bbbBbbbb...", "...bbBBbbbb...", "..bbbBbbbbbb..", "..bbBBBbbBbb..", "...bBBBBBBb..."]);
            let mut pal = g(0xE8487C, 0xF8F0F0);
            pal.iter_mut().filter(|c| c.0 == 'b' || c.0 == 'B').for_each(|c| c.1 = if c.0 == 'b' { 0xA89880 } else { 0x80705C });
            t.art(&pal)
        }
        PAPYRUS => haute(f, &g(0x9CB850, 0xC8B068), |p| {
            for (x, h) in [(3, 6), (8, 4), (12, 7)] {
                for y in h..32 {
                    p(x, y, if y % 7 == 0 { 'v' } else { 't' });
                }
                for k in 0..11 {
                    let a = (k as f32 / 10.0 * 200.0 - 10.0f32).to_radians();
                    for r in 1..6 {
                        p(x + (a.cos() * r as f32).round() as i32, h - (a.sin() * r as f32 * 0.8).round() as i32 + r / 4, if r > 3 { 'y' } else if k % 2 == 0 { 'p' } else { 'v' });
                    }
                }
            }
        }),
        HIBISCUS => buisson(0x3E7A3A, 34, &[".qp.", "qppp", "ppyy", ".pr."], &g(0xE4304C, 0xF8E060), graine),
        CREOSOTIER => buisson(0x7A8A44, 42, &["qp"], &g(0xF0D43C, 0xF0D43C), graine),
        SALICORNE => epis(&[(2, 9, 6), (4, 7, 8), (7, 8, 7), (9, 6, 9), (12, 8, 7), (14, 10, 5)], false, &["..tuutuutuut...."], &g(0x7AA850, 0xC05048)),
        OYAT => touffe([0x6E7E50, 0x94A470, 0xB4C490, 0xD8DCB0], graine),
        ASPHODELE => epis(&[(5, 1, 8), (11, 3, 7)], true, &["..v..v..v..v..v.", "...v.uv.uv.uv...", "....vuuvuuvu...."], &g(0xF0E8E8, 0xC08070)),
        VERGE_D_OR => epis(&[(3, 3, 6), (7, 1, 7), (12, 2, 7)], true, HERBE, &g(0xECB820, 0xC08810)),
        ASTER_SAUVAGE => semis(&[(4, 2), (11, 1), (8, 6)], RAYONS, HERBE, &g(0x9474CC, 0xF0C430)),
        ASCLEPIADE => semis(&deux, &[".q.q.q.", "qpqpqpq", "pyrpryp", ".r.p.r."], FEUILLES, &g(0xE07040, 0xF8C840)),
        AIL_SAUVAGE => semis(&deux, &[".q.q.", "qpqpq", ".pqp.", "q.p.q"], &["..v...v...v..v..", "..wv..wv.vw..w..", "...wv.uwvwu.wv..", "...uwvuwvuvwu...", "....uuuuuuuu...."], &g(0xE8E4F0, 0xC0C8A0)),
        _ => semis(&trois, RAYONS, &["..v..v..v..v..v.", "..uv.uv.uv.uv...", "...uvuuvuuvu...."], &g(0xF0CC48, 0xC87820)),
    })
}

fn haute_de(b: u32) -> bool {
    shared::apport::haute(b)
}

pub fn objet(id: u32) -> Option<Art> {
    let l = |t: &[(u32, [u32; 3])]| t.iter().find(|x| x.0 == id).map(|x| x.1);
    if let Some(c) = LINGOTS.iter().find(|x| x.0 == id).map(|x| x.1) {
        let pal = [('k', art::shade(c, 0.42)), ('X', art::shade(c, 1.18)), ('x', c), ('d', art::shade(c, 0.74))];
        return Some(image(&["", "", "", "", "....kkkkkkkkk", "...kXXXXXXXXk", "..kXxxxxxxxkdk", ".kxxxxxxxxkddk", ".kkkkkkkkkkddk", ".kddddddddkdk", ".kkkkkkkkkkk"], &pal));
    }
    if let Some(t) = l(BRUTS) {
        let pal = [('k', art::shade(t[0], 0.6)), ('a', t[0]), ('b', t[1]), ('c', t[2]), ('g', 0x8C8C8E)];
        return Some(image(&["", "", ".....kkkkk", "...kkbbabbkk", "..kbccbaabgbk", "..kbcbbaaggbk", ".kabbbabbbgabk", ".kbbaabccbbabk", ".kbgabbcbbabbk", ".kaggabbbaabak", "..kggbaabbbak", "..kabbbabbakk", "...kkaabakk", ".....kkkkk"], &pal));
    }
    if let Some(t) = l(MINERAUX) {
        let pal = [('k', art::shade(t[0], 0.6)), ('a', t[0]), ('b', t[1]), ('c', t[2])];
        return Some(image(if id % 2 == 0 { &["", "", "", "......kkk", ".....kccbk", "....kccbbak", "....kcbbbak", ".kkkkbbbaakkk", "kccbkkbaakccbk", "kcbbakkkkcbbak", "kcbbbakkcbbbak", "kbbbaakkbbbaak", ".kaaakk.kaaak", "..kkk....kkk"] } else { &["", "", ".......kk", "......kcbk", "..kk..kcbk", ".kcbk.kcbak.kk", ".kcbakkcbakkcbk", ".kcbakkcbakkcbk", ".kbbakkbbakcbak", ".kbbakkbbakbbak", ".kbbaakbbaabbak", "..kbbaabbaabak", "...kkaaaaaakk", ".....kkkkkk"] }, &pal));
    }
    if let Some(t) = l(GEMMES) {
        let pal = [('k', art::shade(t[0], 0.55)), ('a', t[0]), ('b', t[1]), ('c', t[2]), ('w', 0xFFFFFF)];
        // Quatre tailles : le brillant, l'emeraude, la goutte et le cabochon.
        let taille: &[&str] = match id % 4 {
            0 => &["", "", "", "...kkkkkkkkkk", "..kccwcbbbbabk", ".kccwcbbbbbaabk", ".kkkkkkkkkkkkkk", "..kcbkcbbakbak", "...kbkcbbakak", "....kkcbbakk", ".....kkbakk", "......kbak", ".......kk"],
            1 => &["", "....kkkkkkkk", "...kcccccccbk", "..kckkkkkkkkbk", "..kckwccbbbkbk", "..kckccbbbbkbk", "..kckccbbbbkak", "..kckcbbbbakak", "..kckbbbbaakak", "..kckbbbaaakak", "..kbkkkkkkkkak", "...kbaaaaaaak", "....kkkkkkkk"],
            2 => &["", ".......kk", "......kcbk", "......kcbk", ".....kccbbk", "....kcwcbbak", "....kcccbbak", "...kcccbbbaak", "...kccbbbbaak", "...kcbbbbbaak", "...kbbbbbaaak", "....kbbbaaak", ".....kaaaak", "......kkkk"],
            _ => &["", "", "", ".....kkkkkk", "...kkccccbbkk", "..kccwwccbbbak", "..kcwwccbbbbak", ".kcccccbbbbbaak", ".kccccbbbbbbaak", ".kbbbbbbbbbaaak", "..kbbbbbbbaaak", "...kkaaaaaakk", ".....kkkkkk"],
        };
        return Some(image(taille, &pal));
    }
    let verre = [('k', 0x4A5660), ('v', 0xC4DCE4), ('w', 0xF4FCFF), ('m', 0xA8B0B8), ('M', 0xE8EEF2), ('n', 0x6A727C), ('b', 0x7A5230), ('r', 0xC43A2C), ('R', 0xE86A54), ('s', 0x8A2018), ('l', 0xD8DEE4)];
    match id {
        // Une brassee de terre noire, des coquilles d'oeuf et des bouts de paille.
        COMPOST_MUR => Some(image(
            &["", "", "", "", "", "......aab", "....aabcbab", "...abbbbobbb", "..abbwbbbabbc", ".aabbbbcbbbobbc", ".abobbbbbbbbbbc", "abbbbcbbwbabbbcc", "bbabbbbbbbbbcbbc", "bcbbbobbcbbbbbcc", "cbbbbbbbbbbcbccc", ".cccccccccccccc"],
            &[('a', 0x6E5138), ('b', 0x4A3524), ('c', 0x2C1F15), ('o', 0xB59A6C), ('w', 0xDCD2C0)],
        )),
        MERCURE => Some(image(&["", "......bbb", "......bbb", ".....kkkkk", "......kvk", "......kvk", ".....kvwvk", "....kvwvvvk", "...kvMMMmmvk", "...kMMMmmmnk", "...kMMmmmmnk", "...kmmmmmnnk", "....kmmnnnk", ".....kkkkk"], &verre)),
        GAZ_NATUREL => Some(image(&["......nn", ".....nllnn", "......ln", ".....ssss", "....sRRrrs", "...sRRrrrrs", "...sRrrrrrs", "...slllllls", "...slllllls", "...sRrrrrrs", "...sRrrrrrs", "...srrrrrss", "...srrrrrss", "....ssssss", "....nn..nn"], &verre)),
        _ => None,
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Chaque richesse a son dessin, et deux objets ne se confondent pas.
    #[test]
    fn chaque_richesse_se_dessine() {
        let mut vues = std::collections::HashMap::new();
        for b in blocs().filter(|b| neuf(*b).is_some_and(|n| n.pays == "terre") && crate::pixel_science::bloc(*b, 0).is_none()) {
            let a = bloc(b, 0).unwrap_or_else(|| panic!("{} n'a pas de dessin", shared::items::name(b)));
            let pleins = a.px.iter().filter(|p| **p != 0).count();
            assert!(if plante_de(b) { (60..1000).contains(&pleins) } else { pleins == 1024 }, "{} : {pleins} pixels", shared::items::name(b));
            assert!(vues.insert(a.px, b).is_none(), "{} ressemble a une autre", shared::items::name(b));
        }
        for id in objets().filter(|id| objet_de(*id).is_some_and(|o| o.pays == "terre") && !matches!(*id, MULTIMETRE | ANALYSEUR | LOT | CHUTE | BROUETTE | CHARRETTE | OSCILLOSCOPE | CLE_MECANICIEN | COURROIE | OUVRAGE)) {
            let a = objet(id).unwrap_or_else(|| panic!("{} n'a pas de dessin", shared::items::name(id)));
            let n = a.px.iter().filter(|p| **p != 0).count();
            assert!((150..900).contains(&n), "{} : {n} pixels", shared::items::name(id));
            assert!(vues.insert(a.px, id).is_none(), "{} ressemble a une autre", shared::items::name(id));
        }
    }

    /// Toutes les images sur une planche, a regarder : EPICUBE_PLANCHE=/chemin cargo test ... -- --ignored planche_des_richesses.
    #[test]
    #[ignore]
    fn planche_des_richesses() {
        let Ok(ou) = std::env::var("EPICUBE_PLANCHE") else { return };
        let terre = |b: &u32| neuf(*b).is_some_and(|n| n.pays == "terre");
        let mut l: Vec<Art> = blocs().filter(terre).filter_map(|b| bloc(b, 0)).collect();
        l.extend(objets().filter(|id| objet_de(*id).is_some_and(|o| o.pays == "terre")).filter_map(objet));
        planche(&l, &ou);
    }

    pub fn planche(l: &[Art], ou: &str) {
        let (n, par) = (N as usize, 16);
        let haut = l.len().div_ceil(par);
        let mut o = format!("P6 {} {} 255\n", par * (n + 4), haut * (n + 4)).into_bytes();
        for y in 0..haut * (n + 4) {
            for x in 0..par * (n + 4) {
                let p = l.get(y / (n + 4) * par + x / (n + 4)).filter(|_| x % (n + 4) < n && y % (n + 4) < n).map_or(0, |a| a.px[y % (n + 4) * n + x % (n + 4)]);
                let c = if p == 0 { 0x506878 } else { p };
                o.extend([(c >> 16) as u8, (c >> 8) as u8, c as u8]);
            }
        }
        std::fs::write(ou, o).unwrap();
    }
}
