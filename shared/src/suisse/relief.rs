//! Le relief de chaque region (lot A2 du plan Suisse) : on les reconnait sans un arbre. Les hauteurs se comptent depuis
//! les lacs (le niveau de la mer du monde) ; les sommets s'arretent a 225 blocs au-dessus, comme ceux des USA.
//!
//! Les cols : tous les `COL_PAS` blocs d'ouest en est, un chemin muletier traverse le pays du nord au sud sans jamais
//! monter de plus d'un bloc a la fois ni passer 110 blocs, du Jura au Tessin. Pres de lui, ni lac, ni vallee en
//! travers : le terrain du massif, entaille ou remblaye jusqu'au chemin.
use super::regions::{lieu, Lieu, Region, BANDES, TRAVERSEE};
use crate::gen::Seed;
use crate::util::{fbm2, hash};

/// Ce que le relief a de particulier a cet endroit : sa contree et son sol en dependent.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Trait {
    Aucun,
    /// Le Grand Lac et les lacs du Plateau.
    Lac,
    /// Le lac des Prealpes, entre ses falaises.
    LacFalaises,
    /// Le lac du Tessin.
    LacDuSud,
    /// Un lac de haute vallee, au-dessus du niveau des autres (`Colonne::eau`).
    LacHaut,
    /// Les plis du Jura : les falaises blanches, la combe au sommet d'un pli, la tourbiere au fond.
    Falaise,
    Combe,
    Tourbiere,
    /// Les collines serrees de l'Emmental ; la plaine noire du Plateau.
    Emmental,
    PlaineNoire,
    /// Les cretes calcaires et le marais d'altitude des Prealpes.
    CreteCalcaire,
    Marais,
    /// Le fond plat d'une vallee glaciaire, et le glacier.
    Auge,
    Glacier,
    /// Le fond des Grandes vallees, le fleuve, et les vignes en terrasses de leur versant au soleil.
    Plaine,
    Terrasses,
    /// Le chemin muletier d'un col.
    Chemin,
}

#[derive(Clone, Copy, Debug)]
pub struct Colonne {
    pub h: i32,
    pub lieu: Lieu,
    pub trait_: Trait,
    /// Le lit du fleuve.
    pub riviere: bool,
    /// Le niveau de l'eau : celui des lacs, ou plus haut dans un lac de haute vallee.
    pub eau: i32,
    /// Une tache lente (-1 a 1), la meme pour toute une contree : foret ou clairiere, vigne ou verger.
    pub tache: f64,
}

pub(crate) fn lisse(a: f64, b: f64, v: f64) -> f64 {
    let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub(crate) fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// Un relief en marches : des paliers plats de `pas` blocs, entre deux ressauts.
fn marches(h: f64, pas: f64, raide: f64) -> f64 {
    let k = (h / pas).floor();
    let f = h / pas - k;
    (k + lisse(raide, 1.0, f)) * pas
}

pub(crate) struct Bruits {
    pub seed: Seed,
    pub x: f64,
    pub z: f64,
}

impl Bruits {
    pub fn n(&self, sel: u32, echelle: f64, oct: u32) -> f64 {
        fbm2(self.x / echelle, self.z / echelle, self.seed.wrapping_add(0x5B00 + sel), oct) as f64
    }
    /// Des cretes : 1 sur l'arete, 0 au fond.
    fn crete(&self, sel: u32, echelle: f64, oct: u32) -> f64 {
        (1.0 - self.n(sel, echelle, oct).abs() * 2.4).max(0.0)
    }
    /// Une grande tache : 0 dehors, 1 dedans.
    fn tache(&self, sel: u32, echelle: f64, seuil: f64) -> f64 {
        lisse(seuil, seuil + 0.09, self.n(sel, echelle, 2))
    }
}

/// D'ouest en est, un col tous les `COL_PAS` blocs.
pub const COL_PAS: i32 = 1536;
/// Le plus haut d'un col, au-dessus des lacs.
pub const COL_HAUT: f64 = 106.0;

/// La hauteur du chemin des cols au milieu de chaque region, du nord au sud.
const CHEMIN: [f64; 7] = [44.0, 12.0, 66.0, COL_HAUT, 12.0, COL_HAUT, 14.0];

/// Le chemin muletier le plus proche : sa distance d'ouest en est, et sa hauteur.
pub fn chemin(seed: Seed, x: i32, z: i32, l: &Lieu) -> (f64, f64) {
    let fx = x as f64;
    let xc = axe(seed, (fx / COL_PAS as f64).round() as i32, z);
    // Sa hauteur suit la traversee : d'un milieu de region au suivant, en douceur.
    let mut debut = 0.0;
    let mut milieux = [0.0; 7];
    for (k, (_, large)) in BANDES.iter().enumerate() {
        milieux[k] = debut + *large as f64 / 2.0;
        debut += *large as f64;
    }
    let u = l.u.clamp(0.0, TRAVERSEE as f64);
    let i = milieux.iter().rposition(|m| *m <= u);
    let h = match i {
        None => CHEMIN[0],
        Some(6) => CHEMIN[6],
        Some(i) => mix(CHEMIN[i], CHEMIN[i + 1], lisse(milieux[i], milieux[i + 1], u)),
    };
    ((fx - xc).abs(), h)
}

/// Ou passe le chemin du col `k` a la hauteur `z` : il serpente doucement autour de `k * COL_PAS`.
pub fn axe(seed: Seed, k: i32, z: i32) -> f64 {
    let (fz, fk) = (z as f64, k as f64);
    k as f64 * COL_PAS as f64 + 90.0 * fbm2(fz / 700.0, fk * 3.1, seed.wrapping_add(0x5B70), 2) as f64 + 40.0 * fbm2(fz / 180.0, fk * 3.7, seed.wrapping_add(0x5B71), 2) as f64
}

/// La hauteur d'une region a cet endroit, et son trait ; `calme` (0 a 1) : pres d'un col, ni lac ni vallee en travers.
fn profil(b: &Bruits, region: Region, part: f64, calme: f64) -> (f64, Trait) {
    let fin = b.n(1, 64.0, 4);
    let moyen = b.n(2, 240.0, 3);
    let libre = 1.0 - calme;
    match region {
        Region::Jura => {
            // De longs plis paralleles, du sud-ouest au nord-est ; plus hauts vers le Plateau.
            let s = (b.z * 0.93 - b.x * 0.36 + b.n(3, 520.0, 3) * 160.0) / 196.0;
            let onde = 0.5 + 0.5 * (s * std::f64::consts::TAU).cos();
            let pli = lisse(0.22, 0.78, onde);
            let force = 0.55 + 0.45 * lisse(0.0, 0.8, part);
            let mut h = 16.0 + moyen * 6.0 + fin * 4.0 + pli * (52.0 + 22.0 * b.n(4, 300.0, 2)) * force;
            // La combe : le haut du pli s'est creuse.
            let combe = lisse(0.84, 0.96, onde) * b.tache(5, 380.0, 0.12) * libre;
            if combe > 0.02 {
                h -= combe * (20.0 + 3.0 * b.crete(6, 11.0, 2));
                return (h, if combe > 0.4 { Trait::Combe } else { Trait::Aucun });
            }
            // Les falaises blanches : le flanc du pli casse en bancs de calcaire.
            let falaise = lisse(0.3, 0.45, onde) * (1.0 - lisse(0.6, 0.72, onde)) * b.tache(7, 300.0, 0.05) * libre;
            if falaise > 0.02 {
                return (mix(h, marches(h, 11.0, 0.62), falaise), if falaise > 0.45 { Trait::Falaise } else { Trait::Aucun });
            }
            // La tourbiere : le fond plat d'un pli, assez haut.
            let tourbe = lisse(0.16, 0.05, onde) * b.tache(8, 260.0, 0.1) * lisse(0.25, 0.5, part) * libre;
            if tourbe > 0.02 {
                return (mix(h, 22.0 + moyen * 3.0 + fin * 0.8, tourbe), if tourbe > 0.4 { Trait::Tourbiere } else { Trait::Aucun });
            }
            (h, Trait::Aucun)
        }
        Region::Plateau => {
            let mut h = 9.0 + moyen * 8.0 + 12.0 * b.crete(9, 170.0, 3) + fin * 3.0;
            // L'Emmental : des collines serrees, des fosses.
            let emme = b.tache(10, 460.0, 0.22) * libre;
            if emme > 0.02 {
                h = mix(h, 14.0 + 34.0 * b.crete(11, 70.0, 4) + moyen * 6.0, emme);
                return (h, if emme > 0.4 { Trait::Emmental } else { Trait::Aucun });
            }
            // Le Grand Lac, une fois par grande aire, au milieu du Plateau ; et de petits lacs.
            let grand = b.tache(12, 1100.0, 0.18) * lisse(0.12, 0.32, part) * lisse(0.9, 0.7, part) * libre;
            if grand > 0.02 {
                let h = mix(h, -26.0 + fin * 5.0, lisse(0.0, 0.55, grand));
                return (h, if h < 0.0 { Trait::Lac } else { Trait::Aucun });
            }
            let petit = b.tache(13, 150.0, 0.28) * libre;
            if petit > 0.02 {
                let h = mix(h, -6.0 + fin * 2.0, petit);
                return (h, if h < 0.0 { Trait::Lac } else { Trait::Aucun });
            }
            // La plaine noire : une ancienne tourbiere, plate et basse.
            let noire = b.tache(14, 420.0, 0.26) * libre;
            if noire > 0.02 {
                return (mix(h, 3.5 + fin * 0.8, noire), if noire > 0.4 { Trait::PlaineNoire } else { Trait::Aucun });
            }
            (h, Trait::Aucun)
        }
        Region::Prealpes => {
            // Des montagnes vertes et rondes, de plus en plus hautes vers les Alpes.
            let monte = lisse(0.0, 0.5, part);
            let masse = 0.6 + 0.4 * b.n(15, 520.0, 2);
            let rond = b.crete(16, 300.0, 4);
            let mut h = 26.0 + monte * masse * rond.powf(1.25) * 120.0 + fin * 7.0 + moyen * 6.0;
            // Les cretes calcaires : le haut casse en falaises.
            let calc = lisse(90.0, 120.0, h) * b.tache(17, 340.0, 0.0);
            if calc > 0.02 {
                h = mix(h, marches(h + 8.0 * b.crete(18, 40.0, 3), 13.0, 0.55), calc);
                return (h, if calc > 0.4 { Trait::CreteCalcaire } else { Trait::Aucun });
            }
            // Le lac entre les falaises : un creux profond aux bords raides.
            let lac = b.tache(19, 700.0, 0.32) * lisse(0.15, 0.35, part) * lisse(0.9, 0.7, part) * libre;
            if lac > 0.02 {
                let h = mix(h.max(40.0), -30.0 + fin * 4.0, lisse(0.0, 0.25, lac));
                return (h, if h < 0.0 { Trait::LacFalaises } else { Trait::Aucun });
            }
            // Le marais d'altitude : une cuvette plate, a mi-hauteur.
            let marais = b.tache(20, 260.0, 0.3) * lisse(40.0, 55.0, h) * libre;
            if marais > 0.02 {
                return (mix(h, 58.0 + moyen * 4.0 + fin * 0.6, marais), if marais > 0.4 { Trait::Marais } else { Trait::Aucun });
            }
            (h, Trait::Aucun)
        }
        Region::HautesAlpes => {
            // Des aretes, des pics, et des vallees en auge qui les coupent.
            let masse = 0.7 + 0.3 * b.n(21, 600.0, 2);
            let arete = b.crete(22, 330.0, 5);
            let mont = 82.0 + masse * arete.powf(1.35) * 150.0 + fin * 9.0 + moyen * 10.0;
            let vallee = b.n(23, 460.0, 3).abs().min(b.n(24, 300.0, 3).abs() * 1.6);
            let auge = (1.0 - lisse(0.035, 0.15, vallee)) * libre;
            let fond = 30.0 + moyen * 6.0 + fin * 1.5;
            let h = mix(mont, fond, auge.powf(0.7));
            // Le glacier : une langue de glace, presque plate, entre les cimes.
            let glace = b.tache(25, 520.0, 0.16) * lisse(132.0, 158.0, mont) * (1.0 - auge);
            if glace > 0.02 {
                let h = mix(h, (168.0 + moyen * 14.0 + fin * 2.0).min(h + 6.0), glace);
                return (h, if glace > 0.5 { Trait::Glacier } else { Trait::Aucun });
            }
            (h, if auge > 0.75 { Trait::Auge } else { Trait::Aucun })
        }
        Region::GrandesVallees => {
            // Une plaine etroite entre deux murs, d'ouest en est ; le fleuve serpente au milieu.
            let milieu = 0.5 + 0.09 * b.n(26, 800.0, 2);
            let d = (part - milieu).abs();
            let mur = lisse(0.17, 0.36, d);
            let haut = 70.0 + 70.0 * b.crete(27, 260.0, 4) + fin * 8.0;
            let plaine = 8.0 + moyen * 1.5 + fin * 0.8;
            let mut h = mix(plaine, haut, mur.powf(1.3));
            // Le versant au soleil (au nord du fleuve) porte des vignes en terrasses.
            let vigne = (part < milieu) as u8 as f64 * lisse(0.17, 0.2, d) * (1.0 - lisse(0.3, 0.34, d)) * b.tache(28, 240.0, -0.15) * libre;
            if vigne > 0.02 {
                h = mix(h, marches(h, 3.0, 0.7), vigne);
                return (h, if vigne > 0.4 { Trait::Terrasses } else { Trait::Aucun });
            }
            (h, if mur < 0.05 { Trait::Plaine } else { Trait::Aucun })
        }
        Region::AlpesDuSud => {
            // De hautes vallees ou dorment des lacs, entre des pics de granit.
            let arete = b.crete(29, 260.0, 5);
            let fond = 86.0 + moyen * 10.0 + fin * 2.0;
            let pic = lisse(0.25, 0.85, arete);
            (mix(fond, 150.0 + 60.0 * b.n(30, 400.0, 2).abs() + fin * 10.0, pic * (0.4 + 0.6 * libre)), if pic < 0.08 { Trait::Auge } else { Trait::Aucun })
        }
        Region::Tessin => {
            // Les montagnes descendent vers les lacs du sud, puis la plaine.
            let pente = lisse(0.65, 0.1, part);
            let mont = 30.0 + pente * (60.0 + 80.0 * b.crete(31, 240.0, 4)) + fin * 6.0;
            let collines = 7.0 + moyen * 5.0 + 9.0 * b.crete(32, 120.0, 3) + fin * 2.0;
            let mut h = mix(collines, mont, pente);
            let lac = b.tache(33, 640.0, 0.26) * lisse(0.25, 0.4, part) * lisse(0.85, 0.7, part) * libre;
            if lac > 0.02 {
                let h = mix(h, -24.0 + fin * 4.0, lisse(0.0, 0.4, lac));
                return (h, if h < 0.0 { Trait::LacDuSud } else { Trait::Aucun });
            }
            let plaine = lisse(0.72, 0.85, part);
            h = mix(h, 4.0 + fin * 1.2 + moyen, plaine);
            (h, if plaine > 0.5 { Trait::Plaine } else { Trait::Aucun })
        }
    }
}

/// Les lacs de haute vallee : un par carre de 200 blocs au plus, la ou la vallee s'y prete. Leur eau est plus haute
/// que celle des autres lacs ; un bourrelet les tient tout autour, aucune eau ne pend dans le vide.
fn lac_haut(b: &Bruits, h: f64, calme: f64) -> Option<(f64, f64)> {
    const PAS: f64 = 200.0;
    if calme > 0.05 {
        return None;
    }
    let (cx, cz) = ((b.x / PAS).floor() as i32, (b.z / PAS).floor() as i32);
    for (dx, dz) in [(0, 0), (1, 0), (0, 1), (1, 1), (-1, 0), (0, -1), (-1, -1), (1, -1), (-1, 1)] {
        let (kx, kz) = (cx + dx, cz + dz);
        let r = hash(kx, 0x5B90, kz, b.seed.n);
        if r % 3 != 0 {
            continue;
        }
        let (px, pz) = ((kx as f64 + 0.3 + (r >> 4 & 255) as f64 / 640.0) * PAS, (kz as f64 + 0.3 + (r >> 12 & 255) as f64 / 640.0) * PAS);
        let rayon = 26.0 + (r >> 20 & 31) as f64;
        let d = ((b.x - px).powi(2) + (b.z - pz).powi(2)).sqrt();
        if d > rayon {
            continue;
        }
        // Le niveau : un peu sous le fond de la vallee, au centre.
        let centre = Bruits { seed: b.seed, x: px, z: pz };
        let niveau = (86.0 + centre.n(2, 240.0, 3) * 10.0).round() - 1.0;
        if h > niveau + 26.0 {
            return None;
        }
        let t = d / rayon;
        return Some(if t < 0.72 { (niveau - 2.0 - 9.0 * (1.0 - t / 0.72).sqrt(), niveau) } else { (h.max(niveau + 1.0 + (t - 0.72) * 3.0), niveau) });
    }
    None
}

/// Le relief d'une colonne.
pub fn colonne(seed: Seed, x: i32, z: i32) -> Colonne {
    let l = lieu(seed, x, z);
    let b = Bruits { seed, x: x as f64, z: z as f64 };
    let (d_col, h_col) = chemin(seed, x, z, &l);
    let calme = 1.0 - lisse(24.0, 150.0, d_col);
    let (mut h, mut trait_) = profil(&b, l.region, l.part, calme);
    let (voisine, poids, part) = l.voisine;
    if poids > 0.0 {
        let (h2, t2) = profil(&b, voisine, part, calme);
        h = mix(h, h2, poids);
        if poids > 0.35 {
            trait_ = t2;
        }
    }
    let mut eau = 0.0;
    if l.region == Region::AlpesDuSud && poids < 0.2 {
        if let Some((fond, niveau)) = lac_haut(&b, h, calme) {
            h = fond;
            if fond < niveau {
                (eau, trait_) = (niveau, Trait::LacHaut);
            }
        }
    }
    // Le fleuve des Grandes vallees, au milieu de la plaine.
    let mut riviere = false;
    if l.region == Region::GrandesVallees && poids < 0.1 && calme < 0.5 {
        let milieu = 0.5 + 0.09 * b.n(26, 800.0, 2) + 0.025 * b.n(34, 120.0, 2);
        let d = (l.part - milieu).abs() * BANDES[4].1 as f64;
        if d < 11.0 {
            h = mix(h, -4.0 + d * 0.25, lisse(11.0, 6.0, d));
            riviere = d < 7.0;
        }
    }
    // Le chemin du col : le terrain est entaille ou remblaye jusqu'a lui.
    let marge = 4.0 + (h - h_col).abs() * 0.85;
    let w = 1.0 - lisse(2.5, 2.5 + marge, d_col);
    if w > 0.0 {
        h = mix(h, h_col + 0.4 * b.n(35, 30.0, 2), w);
        if d_col < 2.5 {
            (trait_, riviere, eau) = (Trait::Chemin, false, 0.0);
        } else if h > eau && trait_ == Trait::LacHaut {
            eau = 0.0;
        }
    }
    let tache = fbm2(x as f64 / 230.0, z as f64 / 230.0, seed.wrapping_add(0x5C01), 3) as f64;
    let h = (h.round() as i32).clamp(-60, 225) + seed.sea();
    let eau = if eau > 0.0 && (eau as i32 + seed.sea()) > h { eau as i32 + seed.sea() } else { seed.sea() };
    Colonne { h, lieu: l, trait_, riviere, eau, tache }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terre::{graine, SUISSE};

    /// A2 : pour cent graines, un chemin des cols mene du bord nord du Jura au bord sud du Tessin sans jamais monter
    /// de plus d'un bloc a la fois, ni passer 110 blocs au-dessus des lacs, ni prendre l'eau.
    #[test]
    fn l_essai_des_cols() {
        let places: Vec<i32> = (0..100).collect();
        crate::util::en_parallele(&places, |&g| {
            let seed = graine(Seed::current(g as u32 * 7919 + 11), SUISSE);
            let sea = seed.sea();
            // Le bord nord du Jura, au col le plus proche de l'ouest du depart.
            let x0 = (g % 5 - 2) * COL_PAS;
            let z0 = (-1600..-1000).find(|z| lieu(seed, x0, *z).u < 8.0).unwrap_or_else(|| panic!("graine {g} : pas de bord nord"));
            let centre = |z: i32| axe(seed, x0 / COL_PAS, z).round() as i32;
            let (mut x, mut avant) = (centre(z0), colonne(seed, centre(z0), z0).h);
            let mut z = z0;
            while lieu(seed, x, z).u < TRAVERSEE as f64 - 8.0 && z < z0 + 7600 {
                z += 1;
                let nx = centre(z);
                // On marche vers le centre du chemin un bloc a la fois.
                while x != nx {
                    x += (nx - x).signum();
                    let h = colonne(seed, x, z).h;
                    assert!((h - avant).abs() <= 1, "graine {g} : marche de {} en ({x}, {z})", h - avant);
                    avant = h;
                }
                let c = colonne(seed, x, z);
                assert!((c.h - avant).abs() <= 1, "graine {g} : marche de {} en ({x}, {z}), {:?}", c.h - avant, c.lieu.region);
                assert!(c.h > sea && c.h <= sea + 110, "graine {g} : hauteur {} en ({x}, {z})", c.h - sea);
                assert!(c.eau <= c.h, "graine {g} : de l'eau sur le chemin en ({x}, {z})");
                avant = c.h;
            }
            assert!(z < z0 + 7600, "graine {g} : le Tessin n'est jamais venu");
        });
    }

    /// Chaque region a sa hauteur : le Plateau bas, les Hautes Alpes hautes, les Grandes vallees creusees ; les cimes
    /// passent 170 blocs, et aucune ne touche le plafond.
    #[test]
    fn chaque_region_a_sa_hauteur() {
        let seed = graine(Seed::current(7), SUISSE);
        let mut par: std::collections::HashMap<Region, Vec<i32>> = Default::default();
        for (x, z) in (0..120).flat_map(|i| (0..240).map(move |j| (i * 37 - 2200, j * 31 - 1300))) {
            let c = colonne(seed, x, z);
            par.entry(c.lieu.region).or_default().push(c.h - seed.sea());
        }
        let moy = |r: Region| { let v = &par[&r]; v.iter().sum::<i32>() as f64 / v.len() as f64 };
        let max = |r: Region| *par[&r].iter().max().unwrap();
        assert!(moy(Region::Plateau) < 25.0 && moy(Region::HautesAlpes) > 90.0, "{} {}", moy(Region::Plateau), moy(Region::HautesAlpes));
        assert!(moy(Region::Jura) > moy(Region::Plateau) && moy(Region::Prealpes) > moy(Region::Jura));
        assert!(max(Region::HautesAlpes) > 175 && par.values().flatten().all(|h| *h <= 225));
        assert!(par[&Region::GrandesVallees].iter().filter(|h| **h < 14).count() * 4 > par[&Region::GrandesVallees].len(), "le fond de la vallee");
        assert!(par[&Region::Plateau].iter().any(|h| *h < -10), "un lac sur le Plateau");
    }

    /// Un lac de haute vallee : son eau ne touche que des colonnes plus hautes qu'elle, ou d'autres colonnes du lac.
    #[test]
    fn les_lacs_hauts_ne_fuient_pas() {
        let seed = graine(Seed::current(7), SUISSE);
        let mut vus = 0;
        for (x, z) in (0..200).flat_map(|i| (0..200).map(move |j| (i * 3 + 300, j * 4 + 4300))) {
            let c = colonne(seed, x, z);
            if c.eau <= seed.sea() || c.h >= c.eau {
                continue;
            }
            vus += 1;
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let v = colonne(seed, x + dx, z + dz);
                assert!(v.h >= c.eau || v.eau == c.eau, "l'eau fuit en ({x}, {z}) vers ({}, {})", x + dx, z + dz);
            }
        }
        assert!(vus > 0, "aucun lac haut");
    }
}
