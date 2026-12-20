//! Les textures de la sixieme etape des USA : les donjons, les objets de legende et ce qu'on ne fait qu'avec une matiere
//! de chaque rive. Memes regles que `pixel_usa`, dont elles prennent les outils.
use crate::pixel_usa::{image, N};
use crate::pixels::art::{noise, rnd, shade};
use crate::pixels::natif::Art;
use crate::pixels::objets::{pxh, shape, G};
use shared::apport as ap;
use shared::blocks::Tile;

const OR: u32 = 0xE2BC5C;

/// L'email shippō : des cercles qui se chevauchent, cernes d'un fil d'or.
fn email(k: usize) -> Art {
    let c = shared::dyes::CONCRETE_RGB[k];
    shape(N, 13000 + k as u32, true, move |x, y| {
        // Les centres d'un damier de pas 8 ; un cercle de rayon 8 autour de chacun.
        let mut fil = false;
        let mut dans = 0;
        for i in -2..=5i32 {
            for j in -2..=5i32 {
                if (i + j) % 2 == 0 {
                    let d = (x - i as f32 * 8.0).hypot(y - j as f32 * 8.0);
                    fil |= (d - 8.0).abs() < 0.62;
                    dans += (d < 8.0) as i32;
                }
            }
        }
        let t = if fil { if (x + y).rem_euclid(16.0) < 8.0 { 0xF4D680 } else { OR } } else if dans > 1 { shade(c, 1.28) } else { c };
        pxh(t, G::Flat, if fil { 0.9 } else { 0.5 }, if fil { 0.7 } else { 0.6 })
    })
}

/// La courtepointe : quatre motifs (asanoha, etoile, vagues, cabane de rondins), chacun en quatre tissus.
fn courtepointe(k: usize) -> Art {
    const TISSUS: [[u32; 3]; 4] = [[0x2C4A7C, 0xF2EAD6, 0xB8382C], [0xA83430, 0xF4E8CC, 0xE2A63C], [0x3C6C4C, 0xF0ECD8, 0xD87C8C], [0x5C3C74, 0xF0E4D0, 0x3C9C98]];
    let [fond, clair, vif] = TISSUS[k / 4];
    let motif = k % 4;
    shape(N, 13100 + k as u32, true, move |x, y| {
        let bord = x < 1.5 || x > 30.5 || y < 1.5 || y > 30.5;
        if bord {
            return pxh(vif, G::Fine, 0.8, 0.0);
        }
        let (u, v) = (x.rem_euclid(16.0) - 8.0, y.rem_euclid(16.0) - 8.0);
        let (a, b) = (u.abs(), v.abs());
        let c = match motif {
            // L'asanoha, la feuille de chanvre : six branches et leurs nervures.
            0 => {
                let trait_ = a < 0.6 || (b - a * 0.5).abs() < 0.62 || (b - (8.0 - a * 0.5)).abs() < 0.62 || (a - (8.0 - b) * 0.6).abs() < 0.62 && b > 2.0 || a > 7.4;
                if trait_ { clair } else if (a < 4.0) ^ (b < 4.0) { shade(fond, 1.18) } else { fond }
            }
            // L'etoile a huit pointes des fermes de l'Ohio.
            1 => {
                let (p, q) = (a.max(b), a.min(b));
                if p < 3.6 { if a + b < 3.6 { vif } else { clair } } else if q < (8.0 - p) * 0.95 { clair } else if p > 4.2 && q > 4.2 { shade(fond, 1.15) } else { fond }
            }
            // Le seigaiha : les vagues en eventail.
            2 => {
                let rang = (y / 8.0).floor();
                let cx = (x + if rang as i32 % 2 == 0 { 0.0 } else { 8.0 }).rem_euclid(16.0) - 8.0;
                let d = cx.hypot(8.0 - y.rem_euclid(8.0));
                if d > 8.2 { shade(fond, 0.85) } else if (d - 7.4).abs() < 0.8 { clair } else if (d - 4.4).abs() < 0.8 { clair } else if d < 1.8 { vif } else { fond }
            }
            // La cabane de rondins : des bandes autour d'un coeur rouge.
            _ => {
                let p = a.max(b);
                let haut = (v < 0.0 && b >= a) || (u < 0.0 && a > b);
                if p < 1.9 { vif } else if ((p - 1.9) / 2.0) as i32 % 2 == 0 { if haut { clair } else { fond } } else if haut { shade(clair, 0.86) } else { shade(fond, 1.22) }
            }
        };
        // La piqure, entre les carres.
        let piqure = (a > 7.5 || b > 7.5) && (x + y).rem_euclid(4.0) < 2.0;
        pxh(if piqure { shade(c, 0.8) } else { c }, G::Fine, if piqure { 0.1 } else { 0.5 }, 0.0)
    })
}

/// Une texture de bloc ; None si ce bloc n'est pas d'ici.
pub fn bloc(b: u32, f: Tile) -> Option<Art> {
    use ap::*;
    if (EMAIL..=EMAIL_15).contains(&b) {
        return (f == 0).then(|| email((b - EMAIL) as usize));
    }
    let graine = 13200 + (b - BLOCS) * 16 + f;
    Some(match (b, f) {
        (COURTEPOINTE, k) if k < 16 => courtepointe(k as usize),
        // La cabine : le plancher de marqueterie et sa fleche, la cage de laiton, le dessous et ses galets.
        (ASCENSEUR, 0) => shape(N, graine, false, |x, y| {
            let (u, v) = ((x - 15.5).abs(), y - 15.5);
            let bord = u.max(v.abs());
            let fleche = (v > -9.0 && v < 0.0 && u < (v + 9.0) * 0.9) || (u < 2.6 && (0.0..9.0).contains(&v));
            let c = if bord > 14.5 { 0x6E5228 } else if bord > 12.6 { OR } else if fleche { 0xF4DC94 } else if ((x / 4.0) as i32 + (y / 4.0) as i32) % 2 == 0 { 0x4A2A20 } else { 0x5C3628 };
            pxh(c, G::Flat, if bord > 12.6 || fleche { 0.8 } else { 0.4 }, if fleche || bord > 12.6 { 0.6 } else { 0.2 })
        }),
        (ASCENSEUR, 1) => shape(N, graine, true, |x, y| {
            let u = x.rem_euclid(16.0) - 7.5;
            let cadre = y < 2.0 || y > 29.5 || (y - 15.5).abs() < 0.8;
            let croix = ((u.abs() - (y.rem_euclid(14.0) - 7.0).abs()).abs()) < 0.9;
            let c = if cadre { OR } else if croix { 0xC89C44 } else if u.abs() > 7.0 { 0xA87C34 } else { 0x2E1C18 };
            pxh(c, G::Metal, if c == 0x2E1C18 { 0.1 } else { 0.8 }, if c == 0x2E1C18 { 0.0 } else { 0.5 })
        }),
        (ASCENSEUR, 2) => shape(N, graine, false, |x, y| {
            let (u, v) = ((x - 15.5).abs(), (y - 15.5).abs());
            let galet = (u - 10.0).hypot(v - 10.0);
            let c = if galet < 1.4 { 0xB8BEC8 } else if galet < 3.6 { 0x5E646E } else if u < 2.0 || v < 2.0 { 0x7A808A } else if u.max(v) > 14.0 { 0x4A4E58 } else { 0x343840 };
            pxh(c, G::Metal, if u < 2.0 || v < 2.0 || galet < 3.6 { 0.8 } else { 0.3 }, 0.3)
        }),
        // Un pied nu et trop long : la plante, cinq orteils ; le reste est le sol d'ici.
        (EMPREINTE, 0) => shape(N, graine, false, |x, y| {
            let (u, v) = (x - 16.0, y - 18.0);
            let large = 7.4 - ((v - 2.0) / 5.0).abs() * 0.55 + if v < -2.0 { 1.4 } else { -0.6 };
            let plante = v > -7.5 && v < 13.0 && u.abs() < large;
            let talon = (u / 6.2).hypot((v - 9.0) / 5.0) < 1.0;
            let orteil = (0..5).any(|k| {
                let (cx, cy, r) = ([-7.2, -3.4, 0.2, 3.6, 6.8][k], [-11.5, -12.6, -12.4, -11.2, -9.4][k], [2.5, 1.9, 1.8, 1.6, 1.5][k]);
                (u - cx).hypot(v - cy) < r
            });
            if !(plante || talon || orteil) {
                return None;
            }
            let n = noise(x / 32.0, y / 32.0, 6, 77);
            pxh(if n > 0.6 { 0x5C4430 } else if n > 0.35 { 0x4C3826 } else { 0x3E2E20 }, G::Fine, n * 0.4, 0.0)
        }),
        // La lampe de bambou du telegraphe : eteinte, puis allumee.
        (TELEGRAPHE_PORTAILS, 0 | 1) => shape(N, graine, false, move |x, y| {
            let (u, v) = ((x - 15.5).abs(), (y - 15.5).abs());
            let montant = u.max(v) > 14.0 || x.rem_euclid(8.0) < 1.0 || (y - 15.5).abs() < 0.8;
            let d = u.hypot(v) / 16.0;
            let t: [u32; 3] = if f == 1 { [0xFFFAE0, 0xFFE080, 0xF0A840] } else { [0xE8E0C8, 0xD8CEB0, 0xC4B894] };
            pxh(if montant { 0x6A5A2C } else if d < 0.4 { t[0] } else if d < 0.8 { t[1] } else { t[2] }, G::Flat, if montant { 0.9 } else { 0.4 }, 0.1)
        }),
        // La malle : un laque rouge profond, des grues d'or ; le couvercle bombe et ses lattes.
        (MALLE_JUMELLE, 0) => shape(N, graine, true, move |x, y| {
            let vague = |p: f32| ((x / 32.0 * std::f32::consts::TAU + p).sin() * 2.2 + 22.0 - y).abs() < 0.8;
            let or_ = vague(0.0) || vague(1.6) && y > 21.0;
            let n = noise(x / 32.0, y / 32.0, 3, graine);
            pxh(if or_ { OR } else if y.rem_euclid(32.0) < 1.0 { 0x5A1418 } else if n > 0.6 { 0xB02C28 } else { 0x9C2224 }, G::Flat, if or_ { 0.8 } else { 0.4 }, 0.6)
        }),
        (MALLE_JUMELLE, 1) => shape(N, graine, true, |x, y| {
            let latte = x.rem_euclid(8.0) < 1.0;
            let mon = {
                let (u, v) = (x.rem_euclid(16.0) - 12.0, y.rem_euclid(16.0) - 8.0);
                let d = u.hypot(v);
                (d - 2.6).abs() < 0.7 || d < 0.9
            };
            pxh(if mon { OR } else if latte { 0x64181C } else if y.rem_euclid(16.0) < 2.0 { 0xC8443A } else { 0xAC2A28 }, G::Flat, if latte { 0.1 } else { 0.6 }, 0.6)
        }),
        // Le cadre de sugi et ses carreaux, la vitre de serre et son cadre de bambou : leur image seule.
        (SHOJI_VERRE | PANNEAU_SERRE, 0) => shape(N, graine, true, move |x, y| {
            let pas = if b == SHOJI_VERRE { 8.0 } else { 16.0 };
            let bois = x.rem_euclid(pas) < 1.6 || y.rem_euclid(pas) < 1.6;
            let reflet = (x + y).rem_euclid(16.0) < 2.0;
            if !bois && !reflet {
                return None;
            }
            pxh(if bois { if b == SHOJI_VERRE { 0x8A5638 } else { 0xB8B05C } } else { 0xE8F6FA }, G::Flat, 0.6, if bois { 0.1 } else { 0.8 })
        }),
        // Le vase : une porcelaine bleu pale, ses fentes comblees de turquoise ; son pied et son col unis.
        (VASE_TURQUOISE, 0) => shape(N, graine, true, |x, y| {
            let fente = |a: f32, b: f32, p: f32| (x - 16.0 - a * (y - 16.0) - (y * b + p).sin() * 2.4).abs();
            let d = fente(0.5, 0.4, 0.0).min(fente(-0.7, 0.3, 2.0)).min((y - 12.0 - (x * 0.35).sin() * 2.6).abs());
            pxh(if d < 0.8 { 0x3CC4B4 } else if d < 1.5 { 0x2A7E78 } else if x < 8.0 { 0xE2EAF0 } else if x < 22.0 { 0xCFDAE4 } else { 0xB4C2D0 }, G::Flat, if d < 0.8 { 0.9 } else { 0.5 }, 0.6)
        }),
        (VASE_TURQUOISE, 1) => shape(N, graine, true, |x, y| pxh(if y.rem_euclid(16.0) < 3.0 { 0x3C5C94 } else if x < 10.0 { 0xDCE6EE } else { 0xBCCAD8 }, G::Flat, 0.5, 0.6)),
        // L'eau du bain, sa vapeur et un yuzu ; la bonde.
        (BAIN_BOIS, 0) => shape(N, graine, true, move |x, y| {
            let yuzu = (x - 21.0).hypot(y - 11.0).min((x - 9.0).hypot(y - 22.0));
            if yuzu < 2.6 {
                return pxh(if yuzu < 1.2 { 0xFFE878 } else { 0xF0BC30 }, G::Flat, 0.8, 0.3);
            }
            let n = noise(x / 48.0, y / 20.0, 4, graine);
            let vapeur = noise(x / 32.0, y / 32.0, 3, graine + 1) > 0.68;
            pxh(if vapeur { 0xE0F2F2 } else if n > 0.6 { 0xA4DCD8 } else if n > 0.4 { 0x80C8C6 } else { 0x68B4B6 }, G::Flat, 0.4, 0.6)
        }),
        (BAIN_BOIS, 1) => shape(N, graine, false, |x, y| pxh(if (x - 15.5).hypot(y - 15.5) < 6.0 { 0x2A2420 } else { 0xC89A60 }, G::WoodV, 0.4, 0.0)),
        // Le papier huile de la lampe-tempete : la flamme au milieu.
        (LAMPE_TEMPETE, 0) => shape(N, graine, false, |x, y| {
            let (u, v) = (x - 15.5, y - 18.0);
            let flamme = (u / (4.5 + v * 0.28).max(0.6)).abs() < 1.0 && (-13.0..7.0).contains(&v);
            let barre = x < 1.5 || x > 29.5 || (y - 15.5).abs() < 0.6 && !flamme;
            pxh(if flamme { if v > -4.0 && u.abs() < 2.0 { 0xFFFFFF } else { 0xFFF4B8 } } else if barre { 0x7A4A20 } else if u.abs() < 8.0 { 0xFFD070 } else { 0xF0AC48 }, G::Flat, if flamme { 0.9 } else { 0.5 }, 0.2)
        }),
        // La boite a musique : son cylindre a picots dans sa fenetre ; le disque qui tourne.
        (BOITE_MUSIQUE, 0) => shape(N, graine, false, |x, y| {
            let (u, v) = ((x - 15.5).abs(), (y - 15.5).abs());
            if u > 11.0 || v > 9.0 {
                return pxh(if u > 14.5 || v > 14.5 { 0x5C3420 } else if u < 12.2 && v < 10.2 { OR } else { 0x8A5230 }, G::WoodV, 0.6, 0.2);
            }
            let picot = rnd((x / 2.0) as i32, (y / 2.0) as i32, 5) > 0.8;
            pxh(if picot { 0xFFF0B8 } else if v < 3.0 { 0xE0B050 } else if v < 6.5 { 0xC08C38 } else { 0x8A6024 }, G::Metal, if picot { 0.9 } else { 0.5 }, 0.6)
        }),
        (BOITE_MUSIQUE, 1) => shape(N, graine, false, |x, y| {
            let d = (x - 15.5).hypot(y - 15.5);
            pxh(if d < 1.6 { 0x2A2420 } else if d < 5.0 { 0xC83C34 } else if d < 15.4 { if (d * 0.9) as i32 % 3 == 0 { 0x4A4450 } else { 0x26222C } } else { 0xB8863C }, G::Flat, if d < 5.0 { 0.7 } else { 0.4 }, 0.4)
        }),
        // Le plateau de la table : un soleil levant sur un champ vert, les gouttieres numerotees ; le fronton etoile.
        (TABLE_BILLES, 0) => shape(N, graine, false, |x, y| {
            let (u, v) = (x - 15.5, y - 15.0);
            let d = u.hypot(v);
            let rayon = (u.atan2(v) / std::f32::consts::TAU * 16.0).rem_euclid(1.0) < 0.5;
            let c = if y > 26.0 { if x.rem_euclid(6.0) < 1.2 { 0xE2BC5C } else { 0x22303C } } else if d < 4.6 { 0xD83C34 } else if d < 5.6 { 0xF8ECCC } else if rayon { 0x2E7A68 } else { 0x246254 };
            pxh(c, G::Flat, 0.5, 0.3)
        }),
        (TABLE_BILLES, 1) => shape(N, graine, true, |x, y| {
            let (u, v) = (x.rem_euclid(16.0) - 7.5, y.rem_euclid(16.0) - 7.5);
            let (d, a) = (u.hypot(v), (v.atan2(u) / std::f32::consts::TAU * 5.0 + 0.25).rem_euclid(1.0));
            let etoile = d < 2.4 + (0.5 - a).abs() * 7.0;
            pxh(if etoile { 0xF8ECCC } else if ((y / 4.0) as i32) % 2 == 0 { 0xB8342E } else { 0x2C4474 }, G::Flat, if etoile { 0.8 } else { 0.4 }, 0.3)
        }),
        // La voile du cerf-volant : un losange de papier, un eclair dore entre deux vagues.
        (CERF_VOLANT, 0) => shape(N, graine, false, |x, y| {
            let (u, v) = (x - 15.5, y - 11.0);
            let dedans = if v < 0.0 { u.abs() / 15.0 - v / 11.0 < 1.0 } else { u.abs() / 15.0 + v / 17.0 < 1.0 };
            if !dedans {
                return None;
            }
            let bord = if v < 0.0 { u.abs() / 15.0 - v / 11.0 } else { u.abs() / 15.0 + v / 17.0 } > 0.88;
            let eclair = ((-6.0..1.0).contains(&v) && (u - 2.0 + v * 0.7).abs() < 2.0) || ((0.0..2.4).contains(&v) && (-3.6..4.0).contains(&u)) || ((1.0..9.0).contains(&v) && (u - 3.0 + v * 0.6).abs() < (9.4 - v) * 0.28);
            pxh(if bord { 0x1E2A4C } else if eclair { 0xFFE060 } else if u < 0.0 { 0xC83830 } else { 0xA82C2C }, G::Fine, if eclair { 0.8 } else { 0.4 }, 0.0)
        }),
        _ => return None,
    })
}

/// Le dessin d'un objet ; None s'il n'est pas d'ici.
pub fn objet(id: u32) -> Option<Art> {
    use ap::*;
    const BOIS: [(char, u32); 3] = [('n', 0xB07C48), ('m', 0x7E5430), ('M', 0x573820)];
    let avec = |rangs: &[&str], pal: &[(char, u32)]| {
        let mut p = BOIS.to_vec();
        p.extend_from_slice(pal);
        image(rangs, &p)
    };
    Some(match id {
        LARMES_SQUONK => avec(
            &["......mm", "......nn", ".....gwwg", "......gg", ".....gwgg", "....gw..gg", "...gw.b..gg", "...g..bb..g", "..gw.bBbb.gg", "..g.bBbbbb.g", "..gbbBbbbbbg", "..gbbbbbbbbg", "..gcbbbbbbcg", "...gcbbbbcg", "....gggggg"],
            &[('g', 0xB4CCDA), ('w', 0xF4FCFF), ('b', 0x6CB8E8), ('B', 0xD4F0FF), ('c', 0x3C7CB8)],
        ),
        MARTEAU_HENRY => avec(
            &["........aab", ".......aabbc", "......aalbbbc", ".....aallbbbbc", "....aabbbbbbbc", "....abbbbbbbcc", ".....bbbbbbcck", "......bbrrcck", ".......crrck", "......nrrck", ".....nnm", "....nnm", "...nnm", "..nnm", ".nnm", ".nm"],
            &[('a', 0xC4CCD6), ('l', 0xF2F6FA), ('b', 0x8C96A4), ('c', 0x5C6474), ('k', 0x383E4A), ('r', 0xC83830)],
        ),
        HACHE_BUNYAN => avec(
            &[".....LLL...aa", "...LLrrrr.aab", "..LLrrrrrrabb", ".LLrrrrrrnnbb", ".Lrrrrrrnnmrr", ".LLrrrrnnmrrr", "..LLrrnnmrrRR", "...LLnnm.RRR", "....nnm", "...nnm", "..nnm", ".nnm", "nnm", "nm"],
            &[('L', 0xF0F4F8), ('a', 0xB8C2CE), ('b', 0x7C8694), ('r', 0xC43A30), ('R', 0x84221E)],
        ),
        LASSO_PECOS => avec(
            &["....ssssss", "..ssyyyyyyss", ".ssy......yss", ".sy...w....ys", "ssy..w.w...yss", "sy....w.....ys", "ssy........yss", ".sy........ys", ".ssy......yss", "..ssyyyyyyss", "....ssssssyy", "........yyys", "......yyss", "....yyss", "...yss", "..yy"],
            &[('s', 0xC89038), ('y', 0xFFE088), ('w', 0xC8ECFC)],
        ),
        BESACE_JOHNNY => avec(
            &["....mm....mm", "...m........m", "..m..........m", "..m....gg....m", "..m...grrg...m", ".tttt.rrRr.tttt", "tsttttrrrrtttttu", "tssttttttttttuuu", "tstaatttttttttuu", "ttabbattttttttuu", "ttabbatttnntttuu", "tttaattttnnttuuu", "ttttttttttttttuu", ".tttttttttttuuu", "..uuuuuuuuuuuu"],
            &[('t', 0xC8A46C), ('s', 0xE6CC98), ('u', 0x8E6C40), ('r', 0xD03830), ('R', 0xF88070), ('g', 0x5C9C40), ('a', 0x6C8C4C), ('b', 0x98BC68)],
        ),
        FER_BALEINE => avec(
            &["............ww", "...........wwa", ".........wwwab", "........wwwab", "..w......waab", "..ww.....wnb", "...wa....nn", "...aab..nn", ".....b.nn", "......nr", ".....nrr", "....nn.r", "...nm..r", "..nm..r", ".nm..rr", "nm"],
            &[('w', 0xF8F8F2), ('a', 0xD2D8DC), ('b', 0x94A0AC), ('r', 0xC8B48C)],
        ),
        MONTGOLFIERE => avec(
            &[".....rrwwrr", "...rrrwwwwrrr", "..rrrwwwwwrrrr", ".rrrrwwwwwrrrrR", ".rrrwwwyywwrrrR", ".rrrwwyyyywrrRR", ".rrrwwyyyywrrRR", ".rrrrwwyywwrRRR", "..rrrwwwwwrrRR", "...rrrwwwrrRR", "....rrwwrrRR", ".....k.ee.k", ".....k.ff.k", ".....nnnnnn", ".....mnmnmn", "......MMMM"],
            &[('r', 0xD8403C), ('R', 0x9C2428), ('w', 0xFAF2E0), ('y', 0xF0C040), ('k', 0x6C5A40), ('e', 0xFFE070), ('f', 0xF08030)],
        ),
        CANOE_LAQUE => image(
            &["", "", "..............y", "............rry", "y..........rrrk", "yr.......rrrrk", "krr...rrrrryrk", "kryrrrrrryyrk", ".kryyrryyrrrk", ".krrryyrrrrk", "..krrrrrrrk", "...kkrrrkk", ".....kkk"],
            &[('r', 0xB42824), ('k', 0x221C24), ('y', 0xF0C860)],
        ),
        WAGON_SALON => avec(
            &["", "", ".vvvvvvvvvvvvvv", "vVVVVVVVVVVVVVVv", ".y.....y.....y", ".y.....y.....y", ".y.rr..y..rr.y", ".y.rr..y..rr.y", ".yrrrr.y.rrrry", ".vvvvvvvvvvvvv", ".vyyyyyyyyyyyv", ".vvvvvvvvvvvvv", "..kkkkkkkkkkkk", "...kgk....kgk", "...kkk....kkk"],
            &[('v', 0x28604C), ('V', 0x489478), ('y', 0xE8BC58), ('r', 0xB83438), ('k', 0x2C2C34), ('g', 0x9AA2AE)],
        ),
        LOCO_PACIFIQUE => avec(
            &[".........kkk", ".........kKk", "..........k", "rrrrrr...yk", ".kkkk.y..kk", ".kvvk.yVVVVVVy", ".kvvkVVVVVVVVVy", ".kkkkvvyvvvyvvk", ".rrrkvvyvvvyvvkl", ".rrrkvvyvvvyvvk", ".kkkkkkkkkkkkkkr", ".kgk.kgk.kgk..rr", ".kkk.kkk.kkk.rrr"],
            &[('k', 0x2C2C36), ('K', 0x54545E), ('r', 0xC03C34), ('y', 0xE8BC58), ('v', 0x245444), ('V', 0x3C8068), ('g', 0xA4ACB8), ('l', 0xFFF4B8)],
        ),
        SELLE_ETRIERS => avec(
            &["", "...aa", "..abba.....aa", "..abbbaaaaabba", "..bbbbbbbbbbbb", ".rbbbbbbbbbbbbr", ".rrbbbbbbbbbbrr", "..bbbttttttbbb", "..kkkttsstttkkk", "..k.ktttttttk.k", "..k.k.tttt..k.k", "..yyy.......yyy", ".yy.yy.....yy.yy", ".y...y.....y...y", ".yyyyy.....yyyyy"],
            &[('a', 0xC07C48), ('b', 0x8C5030), ('r', 0xC03C34), ('t', 0x6C8C54), ('s', 0xE8BC58), ('k', 0x4A2C1C), ('y', 0xC8CED6)],
        ),
        MANTEAU_PLUIE => image(
            &["....aabb", "...abbbbbc", "..ssssssssss", ".sssSsssSssss", ".ssSsssSssssSs", "sssssSsssSsssss", "sSssssssssssSss", "ss.sSsssSsss.ss", "sS.ssssssssS.sS", "...sssSsssss", "...abbbbbbbc", "...abbybbybc", "...abbbbbbbc", "...abbbbbbbc", "...bcccccccc"],
            &[('a', 0x5C88B4), ('b', 0x3C6490), ('c', 0x284868), ('s', 0xD0B060), ('S', 0xA08038), ('y', 0xF0E0A0)],
        ),
        HANABI_VERT => image(
            &["..........G.G", "...........G", ".........GGwGG", "...........G", "........g.G.G", ".......gkg", "......gGGkg", ".....wgGGGg", "....rwwgGg", "...rrrwwg", "..rrRrrw", "..rRrrr", "..RRr.n", ".....n", "....n", "...n"],
            &[('g', 0x3C9C50), ('G', 0x84E878), ('w', 0xF8F0DC), ('r', 0x2C7C5C), ('R', 0x185040), ('k', 0x1C2C24), ('n', 0xB88C58)],
        ),
        COMPOST => image(
            &["", "", "", "........v", "......v.vv", ".....vv.v..v", ".......av.vv", ".....aabba.v", "....abbcbbav", "...abcbbbbba", "..abbbbacbbbb", "..bbobbbbbbobc", ".abbbbcbbobbbbc", ".bbcbbbbbbbbcbcc", ".cccccccccccccc"],
            &[('a', 0x7C5836), ('b', 0x5A3E26), ('c', 0x3C2818), ('v', 0x78B048), ('o', 0xE8C078)],
        ),
        BENTO_VOYAGEUR => avec(
            &["", "", ".kkkkkkkkkkkkkk", "krrrrrrkrrrrrrRk", "krwwwwrkrogogrRk", "krwwpwrkrgogorRk", "krwwwwrkrogogrRk", "krrrrrrkrrrrrrRk", "kkkkkkkkkkkkkkkk", "krsssrrkrbbbbrRk", "krssssrkrbabbrRk", "krrrrrrkrrrrrrRk", ".kkkkkkkkkkkkkk", "", "..nnnnnnnnnnnn"],
            &[('k', 0x241C24), ('r', 0xB82C28), ('R', 0x801C20), ('w', 0xFCF8EC), ('p', 0xD84048), ('o', 0xF0A040), ('g', 0x78A848), ('s', 0xF49070), ('b', 0x8C5430), ('a', 0xC08450)],
        ),
        ROULEAU_AVOCAT => image(
            &["", "", ".......wwww", ".....wwwwwwww", "....wwwvvvwwww", "....wwvVVrrwwk", "...kwwvVVrrwwk", "..wwwwwvvrwwwk", ".wwwwwwwwwwwkk", "wwwvvvwwwkkkk", "wwvVVrrwwkk", "wwvVVrrwwkk", "kwwvvrwwwk", ".kwwwwwwkk", "..kkkkkk"],
            &[('w', 0xFBF8EE), ('v', 0x7CA83C), ('V', 0xC8E070), ('r', 0xF07858), ('k', 0x243828)],
        ),
        DAIFUKU => image(
            &["", "", "", "......wwww", "....wwwwwwww", "...wwwwwwwpww", "..wwwwwwwwwwpp", "..wwwwwwrrrwwp", ".wwwwwwrRrrrwpp", ".wwwwwwrrrRrppp", ".pwwwwwwrrrpppq", "..ppwwwwpppppq", "...qqpppppqqq", "..nnnnnnnnnnn", "...mmmmmmmmm"],
            &[('w', 0xFFF6F4), ('p', 0xF4C8CC), ('q', 0xD498A0), ('r', 0xB82438), ('R', 0xF47484), ('n', 0x8CB858), ('m', 0x5C8840)],
        ),
        CREPES_THE => image(
            &["", "", "......yy", ".....yyyy", "...ggyyyygg", "..gGGGyyGGGgg", ".gGGGGssGGGGGg", ".dgGGGssGGGGgd", ".ddggggsggggdd", ".gdddddsddddgg", ".dggggggggsggd", ".ddddddddsdddd", "ccdggggggsggdcc", "wcccdddddsdcccw", ".wwwwccccccwww", "...wwwwwwwww"],
            &[('y', 0xFCE89C), ('g', 0x9CBC58), ('G', 0xC0D880), ('d', 0x6C8C38), ('s', 0xC87828), ('c', 0xB8C4D0), ('w', 0xECF0F4)],
        ),
        PAPIER_CHIFFON => image(
            &["", "....aaaaaaaa", "....abbbbbbbb", "....abbcbbbbbb", "....abbbbbbcbb", "....abbbcbbbbd", "....abcbbbbbbd", "....abbbbbcbbd", "....abbbbbbbbd", "....abbcbbbbbd", "....abbbbbbcbd", "....abbbbcbbbd", "....abcbbbbbbd", "....bbbbbbbcbd", ".....bbdbbdbd", "......d..d.d"],
            &[('a', 0xFCF6E4), ('b', 0xEADFC4), ('c', 0xC4A87C), ('d', 0xB09870)],
        ),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chaque bloc et chaque objet de l'etape a son dessin ; deux faces du meme bloc ne sont jamais pareilles.
    #[test]
    fn tout_est_dessine() {
        for b in ap::ASCENSEUR..=ap::CERF_VOLANT {
            let n = ap::neuf(b).unwrap();
            let arts: Vec<Art> = (0..n.textures as Tile).map(|f| bloc(b, f).unwrap_or_else(|| panic!("{} {f}", n.mot))).collect();
            for i in 0..arts.len() {
                assert!((0..i).all(|j| arts[i].px != arts[j].px), "{} {i}", n.mot);
            }
        }
        for id in ap::LARMES_SQUONK..=ap::PAPIER_CHIFFON {
            let a = objet(id).unwrap_or_else(|| panic!("{}", ap::objet_de(id).unwrap().mot));
            let pleins = a.px.iter().filter(|p| **p >> 24 != 0).count();
            assert!((120..=1000).contains(&pleins), "{} : {pleins}", ap::objet_de(id).unwrap().mot);
        }
    }
}
