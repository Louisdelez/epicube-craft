//! Le relief de chaque region (lot T3) : on les reconnait sans un arbre. Les hauteurs se comptent depuis la mer.
use super::regions::{lieu, Lieu, Region};
use crate::gen::Seed;
use crate::util::{fbm2, hash};

/// Ce que le relief a de particulier a cet endroit : sa contree et son sol en dependent.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Trait {
    Aucun,
    /// La pleine mer ; le golfe du Mexique.
    Mer,
    Golfe,
    GrandLac,
    Badlands,
    Dunes,
    CollinesNoires,
    Geysers,
    /// Un fond de bassin plat et sale.
    Sel,
    Canyon,
    Gypse,
    ValleeBrulante,
    Volcan,
    /// Le fond en auge de la vallee de granite.
    Auge,
}

#[derive(Clone, Copy, Debug)]
pub struct Colonne {
    pub h: i32,
    pub lieu: Lieu,
    pub trait_: Trait,
    /// Le lit d'une riviere, ou d'un torrent a sec plus haut.
    pub riviere: bool,
    /// Le niveau de l'eau : la mer, ou plus haut en amont d'une chute.
    pub eau: i32,
}

fn lisse(a: f64, b: f64, v: f64) -> f64 {
    let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// Un relief en marches : des paliers plats de `pas` blocs, entre deux falaises.
fn marches(h: f64, pas: f64) -> f64 {
    let k = (h / pas).floor();
    let f = h / pas - k;
    (k + lisse(0.72, 1.0, f)) * pas
}

struct Bruits {
    seed: Seed,
    x: f64,
    z: f64,
}

impl Bruits {
    fn n(&self, sel: u32, echelle: f64, oct: u32) -> f64 {
        fbm2(self.x / echelle, self.z / echelle, self.seed.wrapping_add(0x1B00 + sel), oct) as f64
    }
    /// Des cretes : 1 sur l'arete, 0 au fond.
    fn crete(&self, sel: u32, echelle: f64, oct: u32) -> f64 {
        (1.0 - self.n(sel, echelle, oct).abs() * 2.6).max(0.0)
    }
    /// Une grande tache : 0 dehors, 1 dedans.
    fn tache(&self, sel: u32, echelle: f64, seuil: f64) -> f64 {
        lisse(seuil, seuil + 0.09, self.n(sel, echelle, 2))
    }
}

/// La hauteur d'une region a cet endroit, et son trait.
fn profil(b: &Bruits, region: Region, part: f64, l: &Lieu) -> (f64, Trait) {
    let c = l.chaleur;
    let froid = 1.0 - lisse(0.18, 0.42, c);
    let fin = b.n(1, 70.0, 4);
    let moyen = b.n(2, 260.0, 3);
    match region {
        Region::Ocean => (-34.0 + moyen * 14.0 + fin * 4.0, Trait::Mer),
        Region::Atlantique => {
            // Au nord, des caps rocheux et des anses ; au sud, une plaine a fleur d'eau.
            let roc = froid * (8.0 + 20.0 * b.crete(3, 130.0, 3) * lisse(0.0, 0.3, part) + fin * 12.0);
            let plaine = 3.5 + lisse(0.1, 0.9, part) * 9.0 * (1.0 - lisse(0.75, 0.9, c)) + fin * 3.0 + moyen * 3.0;
            let (g, t) = golfe(c, plaine + roc);
            (g, t)
        }
        Region::Appalaches => {
            // De vieilles montagnes : de longues cretes rondes et paralleles, du nord-est au sud-ouest.
            let s = (l.u + b.z * 0.45 + b.n(4, 420.0, 3) * 190.0) / 235.0;
            let onde = 0.5 + 0.5 * (s * std::f64::consts::TAU).cos();
            let large = lisse(0.02, 0.3, part) * (1.0 - lisse(0.75, 1.0, part));
            let haut = 52.0 + 34.0 * froid + 16.0 * moyen;
            (16.0 + fin * 7.0 + large * onde * onde.sqrt() * haut * (0.85 + 0.35 * b.n(5, 150.0, 2)), Trait::Aucun)
        }
        Region::Interieur => {
            let colline = 10.0 + moyen * 9.0 + fin * 5.0;
            let sud = lisse(0.74, 0.84, c);
            let h = mix(colline, 1.2 + moyen * 3.0 + fin * 3.5, sud);
            // Le Grand Lac : un creux large comme une mer, au nord.
            let lac = lisse(0.34, 0.24, c) * lisse(0.12, 0.26, part) * lisse(0.9, 0.74, part) * lisse(-0.12, 0.06, b.n(6, 620.0, 3));
            let (h, t) = golfe(c, h);
            if lac > 0.02 {
                let h = mix(h, -26.0 + fin * 6.0, lac);
                return (h, if h < 0.0 { Trait::GrandLac } else { t });
            }
            // Les petits lacs du nord.
            let etang = lisse(0.34, 0.24, c) * b.tache(7, 85.0, 0.2);
            (mix(h, -4.0, etang), t)
        }
        Region::Plaines => {
            // Un plan incline : il monte vers l'ouest sans qu'on le voie.
            let h = 12.0 + part * 38.0 + moyen * 4.0 + fin * 2.0;
            let noires = b.tache(8, 420.0, 0.3) * lisse(0.45, 0.6, part);
            if noires > 0.02 {
                return (h + noires * (44.0 + 46.0 * b.crete(9, 120.0, 4)), if noires > 0.45 { Trait::CollinesNoires } else { Trait::Aucun });
            }
            if c > 0.7 {
                // Le plateau texan : des tables de calcaire.
                let k = lisse(0.7, 0.8, c) * lisse(0.3, 0.5, part);
                return (mix(h, marches(h + 14.0 * b.n(10, 150.0, 3) + 6.0, 9.0), k), Trait::Aucun);
            }
            let bad = b.tache(11, 360.0, 0.24) * lisse(0.35, 0.5, part);
            if bad > 0.02 {
                let creux = b.crete(12, 46.0, 3);
                return (mix(h, marches(h + 16.0 - 34.0 * creux, 5.0), bad), if bad > 0.4 { Trait::Badlands } else { Trait::Aucun });
            }
            let dunes = b.tache(13, 400.0, 0.2);
            let onde = ((b.x * 0.5 + b.z) / 34.0 + b.n(14, 90.0, 2) * 3.0).sin();
            (h + dunes * (7.0 + onde * 7.0), if dunes > 0.4 { Trait::Dunes } else { Trait::Aucun })
        }
        Region::Rocheuses => {
            // De jeunes montagnes : des aretes aigues, des vallees profondes.
            let large = lisse(0.0, 0.22, part) * (1.0 - 0.6 * lisse(0.8, 1.0, part));
            let masse = 0.55 + 0.45 * b.n(15, 520.0, 2);
            let arete = b.crete(16, 340.0, 5);
            let g = b.tache(17, 380.0, 0.22);
            let h = 52.0 + large * masse * arete.powf(1.5) * 205.0 + fin * 10.0;
            (mix(h, 58.0 + fin * 4.0, g), if g > 0.6 { Trait::Geysers } else { Trait::Aucun })
        }
        Region::Deserts => {
            // Au nord, des chaines etroites entre des bassins plats ; au milieu, le plateau rouge et ses canyons ; au
            // sud, le desert bas.
            let s = (l.u + b.n(18, 300.0, 2) * 90.0) / 260.0;
            let chaine = (0.5 + 0.5 * (s * std::f64::consts::TAU).cos()).powi(3) * (0.6 + 0.6 * b.n(19, 260.0, 2).abs());
            let bassin = 36.0 + moyen * 2.0 + chaine * 88.0 + chaine * fin * 14.0;
            let plateau = marches(58.0 + moyen * 34.0 + fin * 7.0, 15.0);
            let fente = b.n(20, 380.0, 3).abs();
            let canyon = 1.0 - lisse(0.012, 0.11, fente);
            let creuse = marches(mix(plateau, -5.0, canyon), 12.0);
            let creuse = if canyon > 0.97 { -3.0 } else { creuse.max(1.5) };
            let bas = 17.0 + moyen * 7.0 + fin * 3.0 + 52.0 * b.crete(21, 190.0, 4).powi(4);
            let (a, d) = (lisse(0.32, 0.4, c), lisse(0.64, 0.72, c));
            let h = mix(mix(bassin, creuse, a), bas, d);
            if d > 0.5 {
                let brulante = b.tache(22, 330.0, 0.25);
                if brulante > 0.02 {
                    return (mix(h, 2.0 + fin.abs() * 2.0, brulante), if brulante > 0.5 { Trait::ValleeBrulante } else { Trait::Aucun });
                }
                let gypse = b.tache(23, 300.0, 0.2);
                if gypse > 0.02 {
                    let onde = ((b.x + b.z * 0.4) / 21.0 + b.n(24, 60.0, 2) * 3.0).sin();
                    return (mix(h, 20.0 + onde * 5.0, gypse), if gypse > 0.4 { Trait::Gypse } else { Trait::Aucun });
                }
                return (h, Trait::Aucun);
            }
            if a < 0.5 {
                return (h, if chaine < 0.035 && b.n(25, 340.0, 2) > 0.02 { Trait::Sel } else { Trait::Aucun });
            }
            (h, if canyon > 0.12 { Trait::Canyon } else { Trait::Aucun })
        }
        Region::Sierra => {
            // Un bloc bascule : a pic a l'est, en pente douce a l'ouest. Au nord, les cones des Cascades.
            let pente = lisse(0.0, 0.16, part) * (1.0 - part * 0.82);
            let bloc = 16.0 + pente * (128.0 + 46.0 * b.crete(26, 150.0, 4)) + fin * 8.0;
            let auge = 1.0 - lisse(0.03, 0.1, b.n(27, 300.0, 2).abs());
            let bloc = if c > 0.45 { mix(bloc, (bloc - 78.0).max(26.0), auge * lisse(0.1, 0.3, part)) } else { bloc };
            let (cone, au_pied) = volcan(b, l);
            let nord = lisse(0.5, 0.4, c);
            let h = mix(bloc, (bloc * 0.55).max(0.0) + cone, nord);
            (h, if nord > 0.5 && au_pied { Trait::Volcan } else if nord < 0.5 && auge > 0.6 && part > 0.2 { Trait::Auge } else { Trait::Aucun })
        }
        Region::Pacifique => {
            // La vallee centrale, plate, puis les chaines cotieres qui tombent dans la mer.
            let cote = lisse(0.42, 0.62, part);
            let vallee = 8.0 + moyen * 2.0 + fin;
            let chaine = 14.0 + 50.0 * b.crete(28, 170.0, 4) + fin * 8.0;
            let nord = lisse(0.34, 0.24, c);
            (mix(mix(vallee, chaine * 0.9, nord), chaine, cote), Trait::Aucun)
        }
    }
}

/// Au plus chaud du sud, la terre descend dans le golfe du Mexique.
fn golfe(c: f64, h: f64) -> (f64, Trait) {
    let k = lisse(0.93, 0.985, c);
    let h = mix(h, -24.0, k);
    (h, if k > 0.05 && h < 0.0 { Trait::Golfe } else { Trait::Aucun })
}

/// Les volcans des Cascades : un cone par carre de 420 blocs, son cratere au sommet.
fn volcan(b: &Bruits, _l: &Lieu) -> (f64, bool) {
    const PAS: f64 = 420.0;
    let (cx, cz) = ((b.x / PAS).floor() as i32, (b.z / PAS).floor() as i32);
    let mut best: (f64, bool) = (0.0, false);
    for dx in -1..=1 {
        for dz in -1..=1 {
            let (kx, kz) = (cx + dx, cz + dz);
            let r = hash(kx, 0x0CA5, kz, b.seed.n);
            let (px, pz) = ((kx as f64 + 0.25 + (r % 512) as f64 / 1024.0) * PAS, (kz as f64 + 0.25 + (r / 512 % 512) as f64 / 1024.0) * PAS);
            let (rayon, haut) = (170.0 + (r >> 20 & 63) as f64, 105.0 + (r >> 26) as f64);
            let d = ((b.x - px).powi(2) + (b.z - pz).powi(2)).sqrt();
            if d < rayon {
                let t = 1.0 - d / rayon;
                let cone = haut * t.powf(1.35) * 1.15;
                let cratere = if d < 15.0 { cone.min(haut * 0.98) - (15.0 - d) * 0.9 } else { cone };
                if cratere > best.0 {
                    best = (cratere, t > 0.35);
                }
            }
        }
    }
    best
}

/// Le relief d'une colonne.
pub fn colonne(seed: Seed, x: i32, z: i32) -> Colonne {
    let l = lieu(seed, x, z);
    let b = Bruits { seed, x: x as f64, z: z as f64 };
    let (mut h, mut trait_) = profil(&b, l.region, l.part, &l);
    let (voisine, poids, part) = l.voisine;
    if poids > 0.0 {
        let (h2, t2) = profil(&b, voisine, part, &l);
        // Un rivage ne glisse pas d'un coup : on approche de la mer en plage.
        let (a, d) = if l.region == Region::Ocean { (h.max(-36.0), h2.clamp(2.0, 46.0)) } else if voisine == Region::Ocean { (h.min(46.0 + (0.5 - poids) * 300.0), h2.max(-8.0)) } else { (h, h2) };
        h = mix(a, d, poids);
        if l.region == Region::Ocean || voisine == Region::Ocean {
            trait_ = if h < 0.0 { Trait::Mer } else if trait_ == Trait::Mer { t2 } else { trait_ };
        }
    }
    // Les rivieres : un ruban d'eau dans les terres basses, un lit de graviers plus haut.
    let mut riviere = false;
    if !matches!(trait_, Trait::Mer | Trait::Golfe | Trait::GrandLac | Trait::Canyon | Trait::Volcan) {
        let cours = b.n(40, 520.0, 3).abs();
        let bas = 1.0 - lisse(22.0, 40.0, h);
        let lit = 1.0 - lisse(0.007, 0.05, cours);
        if lit > 0.0 {
            h = mix(h, (h - 5.0).max(-3.0), lit);
            h = mix(h, -3.0, lit * bas);
            riviere = cours < 0.016;
        }
    }
    // Le grand fleuve et les bayous, puis la chute qui s'y jette.
    if !matches!(trait_, Trait::Golfe | Trait::GrandLac) {
        let (creuse, lit) = super::eaux::creuser(seed, x, z, &l, h);
        (h, riviere) = (creuse, riviere || lit);
    } else if super::eaux::dans_le_lit(seed, z, &l) {
        // Il sort du lac et entre dans le golfe par un chenal : aucun haut-fond n'y arrete une barque.
        h = h.min(super::eaux::FOND);
    }
    let (h, eau, lit) = super::merveilles::relief(seed, x, z, &l, h);
    let h = (h.round() as i32).clamp(-70, 225) + seed.sea();
    Colonne { h, lieu: l, trait_, riviere: riviere || lit, eau: seed.sea() + eau }
}
